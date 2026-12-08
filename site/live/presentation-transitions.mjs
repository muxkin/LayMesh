import { transitions } from './presentation-transitions-data.mjs';

export function opaquePageRect(list, states, viewport, width, height) {
  const n = list?.nodes?.[0], k = n?.kind;
  if (!n || states?.['0'] || n.opacity !== 1 || n.effects?.length || n.hint || k?.kind !== 'path' || k.stroke || k.fill?.kind !== 'solid' || k.fill.rgba[3] !== 1 || n.transform?.some((v, i) => v !== [1, 0, 0, 1, 0, 0][i])) return null;
  const expected = [{ MoveTo: { x: 0, y: 0 } }, { LineTo: { x: list.width, y: 0 } }, { LineTo: { x: list.width, y: list.height } }, { LineTo: { x: 0, y: list.height } }, 'ClosePath'];
  if (JSON.stringify(k.path) !== JSON.stringify(expected)) return null;
  const sx = width / (viewport[2] - viewport[0]), sy = height / (viewport[3] - viewport[1]);
  const r = [Math.max(0, Math.ceil(-viewport[0] * sx) + 1), Math.max(0, Math.ceil(-viewport[1] * sy) + 1), Math.min(width, Math.floor((list.width - viewport[0]) * sx) - 1), Math.min(height, Math.floor((list.height - viewport[1]) * sy) - 1)];
  return r.every(Number.isFinite) && r[2] > r[0] && r[3] > r[1] ? r : null;
}

export function drawNativeFade(c, from, to, width, height, bounds, progress, opaque = null) {
  if (!c) return;
  c.save();
  try {
    c.resetTransform();
    c.globalAlpha = 1;
    c.globalCompositeOperation = 'source-over';
    c.clearRect(0, 0, width, height);
    if (bounds) {
      const r = bounds.map(v => Math.ceil(v - 0.5));
      c.beginPath();
      c.rect(r[0], r[1], r[2] - r[0], r[3] - r[1]);
      c.clip();
    }
    const image = (bitmap, alpha, mode) => {
      const scale = Math.min(width / bitmap.width, height / bitmap.height);
      c.globalAlpha = alpha;
      c.globalCompositeOperation = mode;
      c.drawImage(bitmap, (width - bitmap.width * scale) / 2, (height - bitmap.height * scale) / 2, bitmap.width * scale, bitmap.height * scale);
    };
    if (progress <= 0 || progress >= 1) {
      image(progress <= 0 ? from : to, 1, 'copy');
      return;
    }
    if (opaque) {
      c.save();
      c.beginPath();
      c.rect(opaque[0], opaque[1], opaque[2] - opaque[0], opaque[3] - opaque[1]);
      c.clip();
      image(from, 1, 'copy');
      image(to, progress, 'source-over');
      c.restore();
      c.beginPath();
      c.rect(0, 0, width, height);
      c.rect(opaque[0], opaque[1], opaque[2] - opaque[0], opaque[3] - opaque[1]);
      c.clip('evenodd');
    }
    image(from, 1 - progress, 'copy');
    image(to, progress, 'lighter');
  } finally {
    c.restore();
  }
}

export function transitionProgress(easing, x) {
  x = Math.max(0, Math.min(1, x));
  if (x === 0 || x === 1) return x;
  if (easing?.Steps) {
    const [n, kind] = easing.Steps;
    const start = ['start', 'jump-start', 'jump-both'].includes(kind);
    const count = n + (kind === 'jump-both' ? 1 : kind === 'jump-none' ? -1 : 0);
    return Math.max(0, Math.min(1, (Math.floor(x * n) + Number(start)) / count));
  }
  const [x1, y1, x2, y2] = easing?.Bezier || [0.42, 0, 0.58, 1];
  const at = (t, a, b) => 3 * (1 - t) ** 2 * t * a + 3 * (1 - t) * t * t * b + t ** 3;
  let lo = 0, hi = 1;
  for (let i = 0; i < 24; i++) {
    const t = (lo + hi) / 2;
    if (at(t, x1, x2) < x) lo = t;
    else hi = t;
  }
  return Math.max(0, Math.min(1, at((lo + hi) / 2, y1, y2)));
}

// Convert LayMesh's stored SkSL gl-transition snippet back into WebGL2 GLSL ES 3.00.
// When `directFramebuffer` is true, `_from`/`_to` are captured via `gl.copyTexImage2D`
// (already bottom-up premultiplied VRAM textures in the same WebGL2 context).
function skslToGlsl300(sksl, directFramebuffer = false) {
  const sampleFrom = directFramebuffer
    ? 'vec4 getFromColor(vec2 uv) { vec4 c = texture(_from, uv); return c.a > 1e-5 ? vec4(c.rgb / c.a, c.a) : vec4(0.0); }'
    : 'vec4 getFromColor(vec2 uv) { return texture(_from, vec2(uv.x, 1.0 - uv.y)); }';
  const sampleTo = directFramebuffer
    ? 'vec4 getToColor(vec2 uv) { vec4 c = texture(_to, uv); return c.a > 1e-5 ? vec4(c.rgb / c.a, c.a) : vec4(0.0); }'
    : 'vec4 getToColor(vec2 uv) { return texture(_to, vec2(uv.x, 1.0 - uv.y)); }';
  const mainUv = directFramebuffer ? 'v_uv' : 'vec2(v_uv.x, 1.0 - v_uv.y)';
  const body = sksl
    .replace(/uniform\s+shader\s+_from\s*;/g, 'uniform sampler2D _from;')
    .replace(/uniform\s+shader\s+_to\s*;/g, 'uniform sampler2D _to;')
    .replace(/uniform\s+shader\s+(\w+)\s*;/g, 'uniform sampler2D $1;')
    .replace(/uniform\s+float2\s+_resolution\s*;/g, 'uniform vec2 _resolution;')
    .replace(/vec4\s+getFromColor\s*\([^)]*\)\s*\{[^}]*\}/g, sampleFrom)
    .replace(/vec4\s+getToColor\s*\([^)]*\)\s*\{[^}]*\}/g, sampleTo)
    .replace(/vec4\s+_texture_(\w+)\s*\([^)]*\)\s*\{[^}]*\}/g, 'vec4 _texture_$1(vec2 uv) { return texture($1, vec2(uv.x, 1.0 - uv.y)); }')
    .replace(/half4\s+main\s*\([\s\S]*$/m, '');
  return `#version 300 es
precision highp float;
in vec2 v_uv;
out vec4 fragColor;
${body}
void main() {
  vec4 c = clamp(transition(${mainUv}), 0.0, 1.0);
  fragColor = vec4(c.rgb * c.a, c.a);
}`;
}

class WebGL2TransitionRunner {
  constructor() {
    this.canvas = null;
    this.gl = null;
    this.programs = new Map();
    this.quad = null;
  }
  ensureGL(w, h) {
    if (typeof OffscreenCanvas === 'undefined') return null;
    if (!this.canvas) {
      this.canvas = new OffscreenCanvas(w, h);
      this.gl = this.canvas.getContext('webgl2', { alpha: true, premultipliedAlpha: true });
      if (!this.gl) return null;
      const gl = this.gl;
      this.quad = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, this.quad);
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
    }
    if (this.canvas.width !== w) this.canvas.width = w;
    if (this.canvas.height !== h) this.canvas.height = h;
    return this.gl;
  }
  program(gl, name, sksl) {
    if (this.programs.has(name)) return this.programs.get(name);
    const compile = (type, src) => {
      const s = gl.createShader(type);
      gl.shaderSource(s, src);
      gl.compileShader(s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) {
        gl.deleteShader(s);
        return null;
      }
      return s;
    };
    const vs = compile(gl.VERTEX_SHADER, `#version 300 es
in vec2 a_pos;
out vec2 v_uv;
void main() { v_uv = a_pos * 0.5 + 0.5; gl_Position = vec4(a_pos, 0.0, 1.0); }`);
    const fs = compile(gl.FRAGMENT_SHADER, skslToGlsl300(sksl));
    if (!vs || !fs) { if (vs) gl.deleteShader(vs); if (fs) gl.deleteShader(fs); return null; }
    const p = gl.createProgram();
    gl.attachShader(p, vs); gl.attachShader(p, fs);
    gl.linkProgram(p);
    gl.deleteShader(vs); gl.deleteShader(fs);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) { gl.deleteProgram(p); return null; }
    this.programs.set(name, p);
    return p;
  }
  uploadTexture(gl, unit, source) {
    const tex = gl.createTexture();
    gl.activeTexture(gl.TEXTURE0 + unit);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, source);
    return tex;
  }
  dispose() {
    if (this.gl) {
      for (const p of this.programs.values()) this.gl.deleteProgram(p);
      if (this.quad) this.gl.deleteBuffer(this.quad);
      this.gl.getExtension('WEBGL_lose_context')?.loseContext();
    }
    this.programs.clear();
    this.gl = null;
    this.canvas = null;
  }
}

export class PageTransitions {
  constructor(renderer) {
    this.vello = renderer;
    this.warmed = new Set();
    this.effects = new Map();
    this.glRunner = new WebGL2TransitionRunner();
  }
  effect(name) {
    if (!name || name === 'none' || name === 'fade') return null;
    const entry = transitions[name];
    if (!entry?.sksl) return null;
    let handle = this.effects.get(name);
    if (!handle) {
      handle = { name, entry };
      this.effects.set(name, handle);
    }
    return handle;
  }
  capture(spec, reverse = false) {
    this.cancel();
    this.error = undefined;
    const s = this.vello;
    if (!spec || spec.name === 'none' || !spec.durationMs || !s.surface || s.lost) return;
    try {
      const bitmap = s.surface.nativeSnapshot?.();
      if (!bitmap) return;
      this.pending = { spec, reverse, bitmap, opaqueRect: s.opaqueRect };
    } catch (error) {
      this.error = String(error);
    }
  }
  captureBitmap(spec, reverse, frame) {
    this.cancel();
    this.error = undefined;
    if (!spec || spec.name === 'none' || !spec.durationMs || !frame?.bitmap) {
      frame?.bitmap?.close?.();
      return;
    }
    this.pending = { spec, reverse, bitmap: frame.bitmap, opaqueRect: frame.opaqueRect };
  }
  navigate(list, navigation) {
    const previous = this.navigation;
    this.navigation = navigation;
    const changed = previous?.pageId && navigation?.pageId && previous.pageId !== navigation.pageId;
    const reverse = changed && navigation.pageNumber < previous.pageNumber;
    const spec = reverse ? this.vello.list?.pageTransition : list.pageTransition;
    this.capture(changed && !navigation.reduced ? spec : null, reverse);
  }
  cancel() {
    this.active?.finish(true);
    if (this.pending) {
      this.pending.bitmap?.close?.();
      this.pending = null;
    }
  }
  retain(keep = new Set()) {
    const kept = keep instanceof Set ? keep : new Set(keep || []);
    for (const name of [...this.effects.keys()]) {
      if (!kept.has(name)) {
        this.effects.delete(name);
        const prog = this.glRunner.programs.get(name);
        if (prog && this.glRunner.gl) this.glRunner.gl.deleteProgram(prog);
        this.glRunner.programs.delete(name);
      }
    }
  }
  warm(spec) {
    if (spec?.name) this.warmed.add(spec.name);
  }
  async play(reduced = false, onVisible = () => {}, deferredPresentation = false) {
    if (reduced) { this.cancel(); onVisible(); return {}; }
    const pending = this.pending;
    this.pending = null;
    if (!pending) { onVisible(); return this.error ? { transitionError: this.error } : {}; }
    const s = this.vello, surface = s.surface, from = pending.bitmap, spec = pending.spec, reverse = !!pending.reverse;
    const width = s.canvas?.width || 1, height = s.canvas?.height || 1;
    const to = surface?.nativeSnapshot?.();
    if (!to) { from?.close?.(); onVisible(); return {}; }

    const entry = transitions[spec.name];
    let gl = null, prog = null, texA = null, texB = null;
    const extraTextures = [];
    if (spec.name !== 'fade' && entry?.sksl) {
      gl = this.glRunner.ensureGL(width, height);
      if (gl) {
        prog = this.glRunner.program(gl, spec.name, entry.sksl);
        if (prog) {
          texA = this.glRunner.uploadTexture(gl, 0, reverse ? to : from);
          texB = this.glRunner.uploadTexture(gl, 1, reverse ? from : to);
          let unit = 2;
          for (const texName of entry.textures || []) {
            let sourceBitmap = null;
            const resId = spec.textures?.[texName];
            const res = resId ? s.images?.get?.(resId) : null;
            if (res?.bytes && typeof createImageBitmap === 'function') {
              try {
                sourceBitmap = await createImageBitmap(new Blob([res.bytes], { type: res.mime || 'image/png' }));
              } catch {}
            }
            if (!sourceBitmap && typeof OffscreenCanvas !== 'undefined') {
              // Deterministic smooth horizontal grayscale ramp fallback if texture asset is omitted.
              const c = new OffscreenCanvas(64, 64), g = c.getContext('2d');
              const grad = g.createLinearGradient(0, 0, 64, 64);
              grad.addColorStop(0, '#000'); grad.addColorStop(1, '#fff');
              g.fillStyle = grad; g.fillRect(0, 0, 64, 64);
              sourceBitmap = c.transferToImageBitmap();
            }
            if (sourceBitmap) {
              const tHandle = this.glRunner.uploadTexture(gl, unit, sourceBitmap);
              sourceBitmap.close?.();
              extraTextures.push({ name: texName, unit, handle: tHandle });
              unit++;
            }
          }
        }
      }
    }

    const opaque = spec.name === 'fade' && from.width === width && from.height === height && pending.opaqueRect && s.opaqueRect
      ? [Math.max(pending.opaqueRect[0], s.opaqueRect[0]), Math.max(pending.opaqueRect[1], s.opaqueRect[1]), Math.min(pending.opaqueRect[2], s.opaqueRect[2]), Math.min(pending.opaqueRect[3], s.opaqueRect[3])]
      : null;
    const validOpaque = opaque && opaque[2] > opaque[0] && opaque[3] > opaque[1] ? opaque : null;
    const request = globalThis.requestAnimationFrame || ((fn) => setTimeout(() => fn(performance.now()), 16));
    const cancel = globalThis.cancelAnimationFrame || clearTimeout;

    let timer, finish, frames = 0, started, wasCancelled = false, visible = false;
    const draw = (p) => {
      if (prog && gl && p > 0 && p < 1) {
        gl.viewport(0, 0, width, height);
        gl.clearColor(0, 0, 0, 0);
        gl.clear(gl.COLOR_BUFFER_BIT);
        gl.useProgram(prog);
        const locPos = gl.getAttribLocation(prog, 'a_pos');
        gl.bindBuffer(gl.ARRAY_BUFFER, this.glRunner.quad);
        gl.enableVertexAttribArray(locPos);
        gl.vertexAttribPointer(locPos, 2, gl.FLOAT, false, 0, 0);
        gl.uniform1i(gl.getUniformLocation(prog, '_from'), 0);
        gl.uniform1i(gl.getUniformLocation(prog, '_to'), 1);
        for (const extra of extraTextures) {
          gl.uniform1i(gl.getUniformLocation(prog, extra.name), extra.unit);
        }
        gl.uniform2f(gl.getUniformLocation(prog, '_resolution'), width, height);
        gl.uniform1f(gl.getUniformLocation(prog, 'ratio'), width / height);
        gl.uniform1f(gl.getUniformLocation(prog, 'progress'), reverse ? 1 - p : p);
        const values = { ...entry.defaultParams, ...spec.params };
        for (const [k, v] of Object.entries(values)) {
          const loc = gl.getUniformLocation(prog, k);
          if (!loc) continue;
          const t = entry.paramsTypes?.[k] || entry.params?.[k]?.type;
          if (t === 'int' || t === 'bool') gl.uniform1i(loc, Number(v) | 0);
          else if (t === 'ivec2' && Array.isArray(v)) gl.uniform2i(loc, Number(v[0]) | 0, Number(v[1]) | 0);
          else if (Array.isArray(v)) {
            if (v.length === 2) gl.uniform2f(loc, v[0], v[1]);
            else if (v.length === 3) gl.uniform3f(loc, v[0], v[1], v[2]);
            else if (v.length === 4) gl.uniform4f(loc, v[0], v[1], v[2], v[3]);
          } else gl.uniform1f(loc, Number(v));
        }
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
        if (surface.isWebGL) {
          surface.drawTransitionCanvas(this.glRunner.canvas, width, height, s.pageBounds);
        } else {
          const ctx = surface.beginNative();
          if (!ctx) return;
          ctx.save();
          ctx.resetTransform();
          ctx.clearRect(0, 0, width, height);
          if (s.pageBounds) {
            const r = s.pageBounds.map(v => Math.ceil(v - 0.5));
            ctx.beginPath(); ctx.rect(r[0], r[1], r[2] - r[0], r[3] - r[1]); ctx.clip();
          }
          ctx.drawImage(this.glRunner.canvas, 0, 0, width, height);
          ctx.restore();
        }
      } else if (surface.isWebGL) {
        surface.drawFade(from, to, width, height, s.pageBounds, p);
      } else {
        const ctx = surface.beginNative();
        if (!ctx) return;
        drawNativeFade(ctx, from, to, width, height, s.pageBounds, p, validOpaque);
      }
      surface.flush();
      s.onPresent?.();
    };

    try {
      await new Promise(resolve => {
        finish = (cancelled = false, presented = false) => {
          if (!finish) return;
          finish = null; cancel(timer); wasCancelled = cancelled; this.active = null;
          if (!presented && !this.disposed && s.surface === surface) {
            try { draw(1); } catch (error) { this.error = String(error); }
          }
          resolve();
        };
        this.active = { finish: value => finish?.(value) };
        const tick = () => {
          if (!finish) return;
          try {
            if (s.surface !== surface) { finish(true); return; }
            const t = Math.min(1, (performance.now() - started) / spec.durationMs);
            draw(transitionProgress(spec.easing, t));
            frames++;
            if (!visible && t > 0) { visible = true; onVisible(); }
            if (t >= 1) finish(false, true);
            else timer = request(tick);
          } catch (error) {
            this.error = String(error);
            finish(true);
          }
        };
        if (!deferredPresentation) draw(0);
        started = performance.now();
        timer = request(tick);
      });
      return {
        transitionName: spec.name,
        transitionMs: performance.now() - started,
        transitionFrames: frames,
        transitionRasterSize: [width, height],
        transitionComposition: prog ? 'webgl2-shader' : 'native-fade',
        transitionCancelled: wasCancelled,
        transitionError: this.error,
      };
    } catch (error) {
      this.error = String(error);
      return { transitionError: this.error };
    } finally {
      finish?.(true);
      if (gl) {
        if (texA) gl.deleteTexture(texA);
        if (texB) gl.deleteTexture(texB);
        for (const extra of extraTextures) gl.deleteTexture(extra.handle);
      }
      from?.close?.();
      to?.close?.();
    }
  }
  dispose() {
    this.disposed = true;
    this.cancel();
    this.glRunner.dispose();
    this.effects.clear();
    this.warmed.clear();
  }
}

const DIRECT_VERT_SRC = `#version 300 es
in vec2 a_pos;
out vec2 v_uv;
void main() {
  v_uv = a_pos * 0.5 + 0.5;
  gl_Position = vec4(a_pos, 0.0, 1.0);
}`;

const DIRECT_FADE_FRAG = `#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D _from;
uniform sampler2D _to;
uniform float progress;
out vec4 fragColor;
void main() {
  fragColor = mix(texture(_from, v_uv), texture(_to, v_uv), progress);
}`;

/**
 * Single-context VRAM WebGL2 transition runner shared by LayMesh Web and Desktop.
 * Captures `_from` and `_to` directly from the compositor's active WebGL2 framebuffer
 * via `gl.copyTexImage2D` (zero CPU readback / cross-context upload -> locked 60Hz VSync at 4K).
 */
export class DirectWebGL2Transitions {
  constructor(compositor) {
    this.compositor = compositor;
    this.gl = compositor.gl;
    this.programs = new Map();
    this.extraTexCache = new Map();
    this.activeCancel = null;
    this.hasFrom = false;

    const gl = this.gl;
    this.quad = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, this.quad);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
    this.texFrom = this._createTex();
    this.texTo = this._createTex();
    this.fallbackMaskTex = this._createGradientTex();
  }

  _createTex() {
    const gl = this.gl;
    const tex = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    return tex;
  }

  _createGradientTex() {
    const gl = this.gl;
    const data = new Uint8Array(64 * 64 * 4);
    for (let y = 0; y < 64; y++) {
      for (let x = 0; x < 64; x++) {
        const v = Math.round(((x + y) / 126) * 255);
        const o = (y * 64 + x) * 4;
        data[o] = v; data[o + 1] = v; data[o + 2] = v; data[o + 3] = 255;
      }
    }
    const tex = this._createTex();
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 64, 64, 0, gl.RGBA, gl.UNSIGNED_BYTE, data);
    return tex;
  }

  _compileShader(type, src) {
    const gl = this.gl;
    const sh = gl.createShader(type);
    gl.shaderSource(sh, src);
    gl.compileShader(sh);
    if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) {
      const log = gl.getShaderInfoLog(sh);
      gl.deleteShader(sh);
      throw new Error(`Transition shader error: ${log}`);
    }
    return sh;
  }

  _getProgram(name) {
    if (this.programs.has(name)) return this.programs.get(name);
    const gl = this.gl;
    let fragSrc = DIRECT_FADE_FRAG;
    if (name !== 'fade' && transitions[name]?.sksl) {
      fragSrc = skslToGlsl300(transitions[name].sksl, true);
    }
    try {
      const vs = this._compileShader(gl.VERTEX_SHADER, DIRECT_VERT_SRC);
      const fs = this._compileShader(gl.FRAGMENT_SHADER, fragSrc);
      const prog = gl.createProgram();
      gl.attachShader(prog, vs);
      gl.attachShader(prog, fs);
      gl.linkProgram(prog);
      gl.deleteShader(vs);
      gl.deleteShader(fs);
      if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) {
        const log = gl.getProgramInfoLog(prog);
        gl.deleteProgram(prog);
        throw new Error(log);
      }
      this.programs.set(name, prog);
      return prog;
    } catch {
      const fallback = this._getProgram('fade');
      this.programs.set(name, fallback);
      return fallback;
    }
  }

  async _ensureExtraTexture(resId, bytes, mime) {
    if (this.extraTexCache.has(resId)) return this.extraTexCache.get(resId);
    try {
      const bmp = await createImageBitmap(new Blob([bytes], { type: mime || 'image/png' }));
      const gl = this.gl;
      const tex = this._createTex();
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, bmp);
      bmp.close?.();
      this.extraTexCache.set(resId, tex);
      return tex;
    } catch {
      return this.fallbackMaskTex;
    }
  }

  captureFrom() {
    this.cancel();
    const gl = this.gl;
    const w = this.compositor.canvas.width;
    const h = this.compositor.canvas.height;
    if (!w || !h) { this.hasFrom = false; return; }
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.texFrom);
    gl.copyTexImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 0, 0, w, h, 0);
    this.hasFrom = true;
  }

  cancel() {
    if (this.activeCancel) {
      const fn = this.activeCancel;
      this.activeCancel = null;
      fn();
    }
  }

  async play(spec, reverse = false, resourceLoader = null) {
    if (!this.hasFrom || !spec || !spec.name || spec.name === 'none' || !spec.durationMs) {
      this.hasFrom = false;
      return null;
    }
    this.hasFrom = false;
    const gl = this.gl;
    const w = this.compositor.canvas.width;
    const h = this.compositor.canvas.height;
    if (!w || !h) return null;

    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, this.texTo);
    gl.copyTexImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 0, 0, w, h, 0);

    const entry = transitions[spec.name] || null;
    const prog = this._getProgram(spec.name);
    const extraTextures = [];
    if (entry?.textures?.length) {
      let unit = 2;
      for (const texName of entry.textures) {
        const resId = spec.textures?.[texName];
        let handle = this.fallbackMaskTex;
        if (resId && resourceLoader) {
          const loaded = await resourceLoader(resId);
          if (loaded?.bytes) {
            handle = await this._ensureExtraTexture(resId, loaded.bytes, loaded.mime);
          }
        }
        extraTextures.push({ name: texName, unit, handle });
        unit++;
      }
    }

    const locPos = gl.getAttribLocation(prog, 'a_pos');
    const locFrom = gl.getUniformLocation(prog, '_from');
    const locTo = gl.getUniformLocation(prog, '_to');
    const locRes = gl.getUniformLocation(prog, '_resolution');
    const locRatio = gl.getUniformLocation(prog, 'ratio');
    const locProg = gl.getUniformLocation(prog, 'progress');

    const paramUniforms = [];
    if (entry) {
      const values = { ...entry.defaultParams, ...spec.params };
      for (const [k, v] of Object.entries(values)) {
        const loc = gl.getUniformLocation(prog, k);
        if (!loc) continue;
        const t = entry.paramsTypes?.[k] || entry.params?.[k]?.type;
        paramUniforms.push({ loc, t, v });
      }
    }
    const extraLocs = extraTextures.map((e) => ({ ...e, loc: gl.getUniformLocation(prog, e.name) }));

    const drawProgress = (p) => {
      gl.viewport(0, 0, w, h);
      gl.disable(gl.SCISSOR_TEST);
      gl.disable(gl.BLEND);
      gl.useProgram(prog);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.quad);
      gl.enableVertexAttribArray(locPos);
      gl.vertexAttribPointer(locPos, 2, gl.FLOAT, false, 0, 0);

      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, reverse ? this.texTo : this.texFrom);
      if (locFrom) gl.uniform1i(locFrom, 0);

      gl.activeTexture(gl.TEXTURE1);
      gl.bindTexture(gl.TEXTURE_2D, reverse ? this.texFrom : this.texTo);
      if (locTo) gl.uniform1i(locTo, 1);

      for (const ex of extraLocs) {
        gl.activeTexture(gl.TEXTURE0 + ex.unit);
        gl.bindTexture(gl.TEXTURE_2D, ex.handle);
        if (ex.loc) gl.uniform1i(ex.loc, ex.unit);
      }

      if (locRes) gl.uniform2f(locRes, w, h);
      if (locRatio) gl.uniform1f(locRatio, w / h);
      if (locProg) gl.uniform1f(locProg, reverse ? 1 - p : p);

      for (const { loc, t, v } of paramUniforms) {
        if (t === 'int' || t === 'bool') gl.uniform1i(loc, Number(v) | 0);
        else if (t === 'ivec2' && Array.isArray(v)) gl.uniform2i(loc, Number(v[0]) | 0, Number(v[1]) | 0);
        else if (Array.isArray(v)) {
          if (v.length === 2) gl.uniform2f(loc, v[0], v[1]);
          else if (v.length === 3) gl.uniform3f(loc, v[0], v[1], v[2]);
          else if (v.length === 4) gl.uniform4f(loc, v[0], v[1], v[2], v[3]);
        } else {
          gl.uniform1f(loc, Number(v));
        }
      }
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      gl.activeTexture(gl.TEXTURE0);
    };

    const durationMs = Math.max(16, spec.durationMs);
    let rafId = 0;
    let frames = 0;
    let cancelled = false;
    const started = performance.now();

    await new Promise((resolve) => {
      const done = (wasCancelled) => {
        if (rafId) { cancelAnimationFrame(rafId); rafId = 0; }
        this.activeCancel = null;
        cancelled = wasCancelled;
        if (!wasCancelled) {
          drawProgress(1);
          gl.flush();
        }
        resolve();
      };
      this.activeCancel = () => done(true);
      const tick = (now) => {
        if (!this.activeCancel) return;
        const t = Math.min(1, (now - started) / durationMs);
        drawProgress(transitionProgress(spec.easing, t));
        frames++;
        if (t >= 1) done(false);
        else rafId = requestAnimationFrame(tick);
      };
      drawProgress(0);
      rafId = requestAnimationFrame(tick);
    });

    return {
      transitionName: spec.name,
      transitionComposition: 'webgl2-shader-direct',
      transitionFrames: frames,
      transitionMs: performance.now() - started,
      transitionCancelled: cancelled,
      transitionError: null,
    };
  }
}
