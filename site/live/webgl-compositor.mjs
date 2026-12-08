// Lightweight WebGL2 hardware projective compositor over unified Rust vello_cpu
// layer textures. Performs hardware 3x3 perspective-correct quad rendering,
// premultiplied alpha blending, reveal clipping, and 4K compositing with zero
// CPU projective warping and zero full-screen putImageData copies.

const VERT_SRC = `#version 300 es
in vec2 a_uv;
uniform vec2 u_res;
uniform vec4 u_src_rect;
uniform mat3 u_matrix;
out vec2 v_uv;
void main() {
  vec2 local = mix(u_src_rect.xy, u_src_rect.zw, a_uv);
  vec3 p = u_matrix * vec3(local, 1.0);
  v_uv = a_uv;
  gl_Position = vec4(
    2.0 * p.x / u_res.x - p.z,
    p.z - 2.0 * p.y / u_res.y,
    0.0,
    p.z
  );
}`;

const FRAG_SRC = `#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_tex;
uniform vec2 u_res;
uniform float u_opacity;
uniform int u_solid;
uniform vec4 u_solid_color;
uniform int u_has_clip;
uniform vec4 u_clip_rect;
uniform mat3 u_clip_inv;
out vec4 fragColor;
void main() {
  if (u_has_clip != 0) {
    vec2 dev = vec2(gl_FragCoord.x, u_res.y - gl_FragCoord.y);
    vec3 cp = u_clip_inv * vec3(dev, 1.0);
    if (abs(cp.z) < 1e-6) discard;
    vec2 cl = cp.xy / cp.z;
    if (cl.x < u_clip_rect.x || cl.y < u_clip_rect.y || cl.x > u_clip_rect.z || cl.y > u_clip_rect.w) {
      discard;
    }
  }
  vec4 c = (u_solid != 0) ? u_solid_color : texture(u_tex, v_uv);
  fragColor = c * u_opacity;
}`;

function compileShader(gl, type, src) {
  const s = gl.createShader(type);
  gl.shaderSource(s, src);
  gl.compileShader(s);
  if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) {
    const log = gl.getShaderInfoLog(s);
    gl.deleteShader(s);
    throw Error('WebGL2 shader error: ' + log);
  }
  return s;
}

function isSoftwareRenderer(renderer) {
  return /(swiftshader|llvmpipe|softpipe|software|basic render|microsoft basic)/i.test(renderer || '');
}

const matBuf = new Float32Array(9);
const clipMatBuf = new Float32Array(9);

function writeColMajor(out, m) {
  out[0] = m[0]; out[1] = m[3]; out[2] = m[6];
  out[3] = m[1]; out[4] = m[4]; out[5] = m[7];
  out[6] = m[2]; out[7] = m[5]; out[8] = m[8];
  return out;
}

export class WebGL2LayerCompositor {
  static _hwSupported = null;

  static hasHardwareWebGL2() {
    if (this._hwSupported !== null) return this._hwSupported;
    try {
      const probe = typeof OffscreenCanvas !== 'undefined'
        ? new OffscreenCanvas(1, 1)
        : (typeof document !== 'undefined' ? document.createElement('canvas') : null);
      if (!probe) return (this._hwSupported = false);
      const gl = probe.getContext('webgl2', {
        alpha: true,
        premultipliedAlpha: true,
        antialias: false,
        depth: false,
        stencil: false,
        failIfMajorPerformanceCaveat: true,
        powerPreference: 'high-performance',
      });
      if (!gl) return (this._hwSupported = false);
      const debugExt = gl.getExtension('WEBGL_debug_renderer_info');
      const device = debugExt
        ? gl.getParameter(debugExt.UNMASKED_RENDERER_WEBGL)
        : gl.getParameter(gl.RENDERER);
      const ok = !isSoftwareRenderer(device);
      gl.getExtension('WEBGL_lose_context')?.loseContext();
      return (this._hwSupported = ok);
    } catch {
      return (this._hwSupported = false);
    }
  }

  static create(canvas, { preserveDrawingBuffer = false, allowSoftwareGL = false, onContextChange = () => {} } = {}) {
    if (!canvas) return null;
    // Probe on a disposable 1x1 canvas first: calling getContext('webgl2') on
    // the real canvas permanently locks it out of getContext('2d') fallback.
    if (!allowSoftwareGL && !this.hasHardwareWebGL2()) return null;
    let gl = null;
    try {
      gl = canvas.getContext('webgl2', {
        alpha: true,
        premultipliedAlpha: true,
        antialias: false,
        depth: false,
        stencil: false,
        preserveDrawingBuffer: true,
        failIfMajorPerformanceCaveat: !allowSoftwareGL,
        powerPreference: 'high-performance',
      });
    } catch {
      return null;
    }
    if (!gl) return null;
    const debugExt = gl.getExtension('WEBGL_debug_renderer_info');
    const device = debugExt
      ? gl.getParameter(debugExt.UNMASKED_RENDERER_WEBGL)
      : gl.getParameter(gl.RENDERER);
    if (!allowSoftwareGL && isSoftwareRenderer(device)) {
      gl.getExtension('WEBGL_lose_context')?.loseContext();
      return null;
    }
    try {
      return new WebGL2LayerCompositor(canvas, gl, device || 'WebGL2 GPU', { preserveDrawingBuffer, onContextChange });
    } catch {
      gl.getExtension('WEBGL_lose_context')?.loseContext();
      return null;
    }
  }

  constructor(canvas, gl, device, { onContextChange = () => {} } = {}) {
    this.canvas = canvas;
    this.gl = gl;
    this.device = device;
    this.backend = 'Vello WebGL2';
    this.lost = false;
    this.onContextChange = onContextChange;
    this.textures = new Map(); // id -> { handle, w, h, nearest, bytes }
    this.textureBytes = 0;
    this.textureAllocated = 0;
    this.textureReleased = 0;
    this.transientHandle = null;
    this.timerExt = gl.getExtension('EXT_disjoint_timer_query_webgl2');
    this.pendingQueries = [];
    this.lastGpuMs = null;

    this._initGL();

    this._onLost = (e) => {
      e.preventDefault();
      this.lost = true;
      this.textureReleased += this.textureBytes;
      this.textures.clear();
      this.textureBytes = 0;
      this.transientHandle = null;
      this.pendingQueries = [];
      this.onContextChange(false);
    };
    this._onRestored = () => {
      this.lost = false;
      this._initGL();
      this.onContextChange(true);
    };
    canvas.addEventListener?.('webglcontextlost', this._onLost);
    canvas.addEventListener?.('webglcontextrestored', this._onRestored);
  }

  _initGL() {
    const gl = this.gl;
    const vs = compileShader(gl, gl.VERTEX_SHADER, VERT_SRC);
    const fs = compileShader(gl, gl.FRAGMENT_SHADER, FRAG_SRC);
    const prog = gl.createProgram();
    gl.attachShader(prog, vs);
    gl.attachShader(prog, fs);
    gl.linkProgram(prog);
    gl.deleteShader(vs);
    gl.deleteShader(fs);
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) {
      const log = gl.getProgramInfoLog(prog);
      gl.deleteProgram(prog);
      throw Error('WebGL2 link error: ' + log);
    }
    this.prog = prog;
    this.loc = {
      a_uv: gl.getAttribLocation(prog, 'a_uv'),
      u_res: gl.getUniformLocation(prog, 'u_res'),
      u_src_rect: gl.getUniformLocation(prog, 'u_src_rect'),
      u_matrix: gl.getUniformLocation(prog, 'u_matrix'),
      u_tex: gl.getUniformLocation(prog, 'u_tex'),
      u_opacity: gl.getUniformLocation(prog, 'u_opacity'),
      u_solid: gl.getUniformLocation(prog, 'u_solid'),
      u_solid_color: gl.getUniformLocation(prog, 'u_solid_color'),
      u_has_clip: gl.getUniformLocation(prog, 'u_has_clip'),
      u_clip_rect: gl.getUniformLocation(prog, 'u_clip_rect'),
      u_clip_inv: gl.getUniformLocation(prog, 'u_clip_inv'),
    };
    this.quad = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, this.quad);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    this.transientHandle = gl.createTexture();
    this._configureTex(this.transientHandle, true);
  }

  _configureTex(handle, nearest) {
    const gl = this.gl;
    const filter = nearest ? gl.NEAREST : gl.LINEAR;
    gl.bindTexture(gl.TEXTURE_2D, handle);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, filter);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, filter);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  }

  pollGpuTimeMs() {
    const gl = this.gl;
    if (!this.timerExt || !this.pendingQueries.length) return this.lastGpuMs;
    const disjoint = gl.getParameter(this.timerExt.GPU_DISJOINT_EXT);
    while (this.pendingQueries.length) {
      const q = this.pendingQueries[0];
      if (!gl.getQueryParameter(q, gl.QUERY_RESULT_AVAILABLE)) break;
      this.pendingQueries.shift();
      if (!disjoint) {
        const ns = gl.getQueryParameter(q, gl.QUERY_RESULT);
        this.lastGpuMs = ns / 1e6;
      }
      gl.deleteQuery(q);
    }
    return this.lastGpuMs;
  }

  renderPlan(plan, velloSurface, pageBounds = null) {
    if (this.lost) return false;
    const gl = this.gl;
    const w = plan.width;
    const h = plan.height;
    if (this.canvas.width !== w || this.canvas.height !== h) {
      this.canvas.width = w;
      this.canvas.height = h;
    }

    // 1. Evict persistent GPU textures no longer in Rust LayerCache
    const retain = new Set(plan.retainIds || []);
    for (const [id, entry] of this.textures) {
      if (!retain.has(id)) {
        gl.deleteTexture(entry.handle);
        this.textureBytes -= entry.bytes;
        this.textureReleased += entry.bytes;
        this.textures.delete(id);
      }
    }

    // 2. Upload newly created persistent textures & collect transient buffers
    const transientData = new Map();
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 4);
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    gl.activeTexture(gl.TEXTURE0);

    for (let i = 0; i < plan.uploads.length; i++) {
      const meta = plan.uploads[i];
      const bytes = velloSurface.gpu_upload_bytes(i);
      if (meta.transient) {
        transientData.set(meta.id, { width: meta.width, height: meta.height, bytes });
      } else {
        const existing = this.textures.get(meta.id);
        if (existing) {
          gl.deleteTexture(existing.handle);
          this.textureBytes -= existing.bytes;
          this.textureReleased += existing.bytes;
        }
        const handle = gl.createTexture();
        this._configureTex(handle, false);
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, meta.width, meta.height, 0, gl.RGBA, gl.UNSIGNED_BYTE, bytes);
        const byteCount = meta.width * meta.height * 4;
        this.textures.set(meta.id, { handle, w: meta.width, h: meta.height, nearest: false, bytes: byteCount });
        this.textureBytes += byteCount;
        this.textureAllocated += byteCount;
      }
    }
    velloSurface.clear_gpu_uploads();

    // 3. Draw all quads in back-to-front painter's order on GPU
    let query = null;
    if (this.timerExt && this.pendingQueries.length < 4) {
      query = gl.createQuery();
      gl.beginQuery(this.timerExt.TIME_ELAPSED_EXT, query);
    }

    gl.viewport(0, 0, w, h);
    gl.disable(gl.SCISSOR_TEST);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);

    if (pageBounds) {
      const sx0 = Math.max(0, Math.ceil(pageBounds[0] - 0.5));
      const sy0 = Math.max(0, Math.ceil(pageBounds[1] - 0.5));
      const sx1 = Math.min(w, Math.ceil(pageBounds[2] - 0.5));
      const sy1 = Math.min(h, Math.ceil(pageBounds[3] - 0.5));
      if (sx1 <= sx0 || sy1 <= sy0) {
        if (query) { gl.endQuery(this.timerExt.TIME_ELAPSED_EXT); this.pendingQueries.push(query); }
        return true;
      }
      gl.enable(gl.SCISSOR_TEST);
      gl.scissor(sx0, h - sy1, sx1 - sx0, sy1 - sy0);
    }

    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.useProgram(this.prog);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.quad);
    gl.enableVertexAttribArray(this.loc.a_uv);
    gl.vertexAttribPointer(this.loc.a_uv, 2, gl.FLOAT, false, 0, 0);
    gl.uniform2f(this.loc.u_res, w, h);
    gl.uniform1i(this.loc.u_tex, 0);

    for (const draw of plan.draws) {
      const r = draw.srcRect;
      gl.uniform4f(this.loc.u_src_rect, r[0], r[1], r[2], r[3]);
      gl.uniformMatrix3fv(this.loc.u_matrix, false, writeColMajor(matBuf, draw.matrix));
      gl.uniform1f(this.loc.u_opacity, draw.opacity);

      if (draw.clipRect && draw.clipInvMatrix) {
        const cr = draw.clipRect;
        gl.uniform1i(this.loc.u_has_clip, 1);
        gl.uniform4f(this.loc.u_clip_rect, cr[0], cr[1], cr[2], cr[3]);
        gl.uniformMatrix3fv(this.loc.u_clip_inv, false, writeColMajor(clipMatBuf, draw.clipInvMatrix));
      } else {
        gl.uniform1i(this.loc.u_has_clip, 0);
      }

      if (draw.solidRgba) {
        const c = draw.solidRgba;
        gl.uniform1i(this.loc.u_solid, 1);
        gl.uniform4f(this.loc.u_solid_color, c[0], c[1], c[2], c[3]);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
        continue;
      }

      gl.uniform1i(this.loc.u_solid, 0);
      const tInfo = transientData.get(draw.texId);
      if (tInfo) {
        gl.bindTexture(gl.TEXTURE_2D, this.transientHandle);
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, tInfo.width, tInfo.height, 0, gl.RGBA, gl.UNSIGNED_BYTE, tInfo.bytes);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      } else {
        const entry = this.textures.get(draw.texId);
        if (!entry) continue;
        gl.bindTexture(gl.TEXTURE_2D, entry.handle);
        if (entry.nearest !== !!draw.nearest) {
          entry.nearest = !!draw.nearest;
          const f = entry.nearest ? gl.NEAREST : gl.LINEAR;
          gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, f);
          gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, f);
        }
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      }
    }

    gl.disable(gl.SCISSOR_TEST);
    if (query) {
      gl.endQuery(this.timerExt.TIME_ELAPSED_EXT);
      this.pendingQueries.push(query);
    }
    this.pollGpuTimeMs();
    return true;
  }

  drawBitmapSource(source, width, height, bounds = null, alpha = 1.0, clearFirst = true) {
    if (this.lost) return;
    const gl = this.gl;
    if (this.canvas.width !== width || this.canvas.height !== height) {
      this.canvas.width = width;
      this.canvas.height = height;
    }
    gl.viewport(0, 0, width, height);
    gl.disable(gl.SCISSOR_TEST);
    if (clearFirst) {
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT);
    }
    if (bounds) {
      const sx0 = Math.max(0, Math.ceil(bounds[0] - 0.5));
      const sy0 = Math.max(0, Math.ceil(bounds[1] - 0.5));
      const sx1 = Math.min(width, Math.ceil(bounds[2] - 0.5));
      const sy1 = Math.min(height, Math.ceil(bounds[3] - 0.5));
      if (sx1 <= sx0 || sy1 <= sy0) return;
      gl.enable(gl.SCISSOR_TEST);
      gl.scissor(sx0, height - sy1, sx1 - sx0, sy1 - sy0);
    }
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.useProgram(this.prog);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.quad);
    gl.enableVertexAttribArray(this.loc.a_uv);
    gl.vertexAttribPointer(this.loc.a_uv, 2, gl.FLOAT, false, 0, 0);
    gl.uniform2f(this.loc.u_res, width, height);
    gl.uniform4f(this.loc.u_src_rect, 0, 0, width, height);
    gl.uniformMatrix3fv(this.loc.u_matrix, false, writeColMajor(matBuf, [1, 0, 0, 0, 1, 0, 0, 0, 1]));
    gl.uniform1f(this.loc.u_opacity, alpha);
    gl.uniform1i(this.loc.u_solid, 0);
    gl.uniform1i(this.loc.u_has_clip, 0);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.transientHandle);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, source);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    gl.uniform1i(this.loc.u_tex, 0);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.disable(gl.SCISSOR_TEST);
  }

  readPixelsUnpremul() {
    if (this.lost) return null;
    const gl = this.gl;
    const w = this.canvas.width, h = this.canvas.height;
    if (!w || !h) return null;
    const raw = new Uint8Array(w * h * 4);
    gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, raw);
    const out = new Uint8Array(w * h * 4);
    const rowBytes = w * 4;
    for (let y = 0; y < h; y++) {
      const srcOff = (h - 1 - y) * rowBytes;
      const dstOff = y * rowBytes;
      for (let x = 0; x < rowBytes; x += 4) {
        const a = raw[srcOff + x + 3];
        if (a === 255) {
          out[dstOff + x] = raw[srcOff + x];
          out[dstOff + x + 1] = raw[srcOff + x + 1];
          out[dstOff + x + 2] = raw[srcOff + x + 2];
          out[dstOff + x + 3] = 255;
        } else if (a > 0) {
          const inv = 255 / a;
          out[dstOff + x] = Math.min(255, Math.round(raw[srcOff + x] * inv));
          out[dstOff + x + 1] = Math.min(255, Math.round(raw[srcOff + x + 1] * inv));
          out[dstOff + x + 2] = Math.min(255, Math.round(raw[srcOff + x + 2] * inv));
          out[dstOff + x + 3] = a;
        }
      }
    }
    return out;
  }

  nativeSnapshot() {
    if (this.lost || !this.canvas?.width || !this.canvas?.height) return null;
    if (typeof OffscreenCanvas !== 'undefined') {
      const copy = new OffscreenCanvas(this.canvas.width, this.canvas.height);
      copy.getContext('2d').drawImage(this.canvas, 0, 0);
      return copy.transferToImageBitmap();
    }
    return null;
  }

  clearTextures() {
    if (this.lost) return;
    const gl = this.gl;
    for (const entry of this.textures.values()) gl.deleteTexture(entry.handle);
    this.textureReleased += this.textureBytes;
    this.textures.clear();
    this.textureBytes = 0;
  }

  dispose() {
    this.canvas?.removeEventListener?.('webglcontextlost', this._onLost);
    this.canvas?.removeEventListener?.('webglcontextrestored', this._onRestored);
    if (!this.lost && this.gl) {
      const gl = this.gl;
      this.clearTextures();
      for (const q of this.pendingQueries) gl.deleteQuery(q);
      this.pendingQueries = [];
      if (this.transientHandle) gl.deleteTexture(this.transientHandle);
      if (this.quad) gl.deleteBuffer(this.quad);
      if (this.prog) gl.deleteProgram(this.prog);
      gl.getExtension('WEBGL_lose_context')?.loseContext();
    }
    this.gl = null;
  }
}
