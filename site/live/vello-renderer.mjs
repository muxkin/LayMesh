// Unified pure-Rust Vello WASM + WebGL2 renderer shared by the website, .zip.html
// web player, offline exporters, and VS Code worker.
import {applyDisplayUpdate} from './display-update.mjs';
import {PageTransitions,opaquePageRect} from './presentation-transitions.mjs';
import {WebGL2LayerCompositor} from './webgl-compositor.mjs';

let velloRuntime = null;
export function setVelloRuntime(bindings) {
  if (bindings?.VelloSurface) velloRuntime = bindings;
}
export function setSurfaceRasterizer() {
  // Handled natively inside Rust VelloSurface (laymesh_render::surface3d).
}

export async function initializeVello() {
  return { vello: true, HEAPU8: { byteLength: 0 } };
}

const matrix = ([a,b,c,d,e,f]) => [a,c,e,b,d,f,0,0,1];
const union = (a,b) => a ? [Math.min(a[0],b[0]),Math.min(a[1],b[1]),Math.max(a[2],b[2]),Math.max(a[3],b[3])] : Array.from(b);
function transformed(b,m){
  let out;
  for(const x of [b[0],b[2]]) for(const y of [b[1],b[3]]){
    const w=m[6]*x+m[7]*y+m[8],px=(m[0]*x+m[1]*y+m[2])/w,py=(m[3]*x+m[4]*y+m[5])/w;
    out=union(out,[px,py,px,py]);
  }
  return out;
}
export function singlePatternCell(bounds,fill){
  if(fill.kind!=='pattern'||!(fill.width>0&&fill.height>0))return false;
  const [a,b,c,d,e,f]=fill.transform,det=a*d-b*c;if(!Number.isFinite(det)||!det)return false;
  const r=transformed(bounds,[d/det,-c/det,(c*f-d*e)/det,-b/det,a/det,(b*e-a*f)/det,0,0,1]),epsilon=1e-9*Math.max(1,fill.width,fill.height);
  return r.every(Number.isFinite)&&r[0]>=-epsilon&&r[1]>=-epsilon&&r[2]<=fill.width+epsilon&&r[3]<=fill.height+epsilon;
}
export function projectedDensity(m,b){
  const ws=[m[6]*b[0]+m[7]*b[1]+m[8],m[6]*b[2]+m[7]*b[1]+m[8],m[6]*b[0]+m[7]*b[3]+m[8],m[6]*b[2]+m[7]*b[3]+m[8]],w=Math.min(...ws);
  if(!Number.isFinite(w)||w<=1e-5)return Infinity;
  const bound=(a,v,c,lo,hi)=>Math.max(Math.abs(a*lo+c),Math.abs(a*hi+c))/(v*v);
  const a=bound(m[0]*m[7]-m[6]*m[1],w,m[0]*m[8]-m[6]*m[2],b[1],b[3]);
  const b0=bound(m[1]*m[6]-m[7]*m[0],w,m[1]*m[8]-m[7]*m[2],b[0],b[2]);
  const c=bound(m[3]*m[7]-m[6]*m[4],w,m[3]*m[8]-m[6]*m[5],b[1],b[3]);
  const d=bound(m[4]*m[6]-m[7]*m[3],w,m[4]*m[8]-m[7]*m[5],b[0],b[2]);
  const sum=a*a+b0*b0+c*c+d*d,det=a*d-b0*c;
  return Math.sqrt((sum+Math.sqrt(Math.max(0,sum*sum-4*det*det)))/2);
}

function strippedListJSON(list) {
  const resources = {};
  for (const [id, r] of Object.entries(list.resources || {})) {
    resources[id] = { mime: r.mime, data: [], fontIndex: r.fontIndex ?? null, family: r.family ?? null };
  }
  return JSON.stringify({ ...list, resources });
}

function localBoundsJS(node) {
  if (velloRuntime?.node_local_bounds) {
    try { return Array.from(velloRuntime.node_local_bounds(JSON.stringify(node))); } catch {}
  }
  const k = node.kind;
  if (k.kind === 'image') {
    const r = k.rect;
    return Array.isArray(r) ? r : [r.x0, r.y0, r.x1, r.y1];
  }
  return [0, 0, 0, 0];
}

function makeSurfaceWrapper(canvas, rasterOnly) {
  let ctx2d = null;
  let staging = null;
  let stagedUnpresented = false;
  let lastRGBA = null;
  let lastW = 0, lastH = 0;
  const ensureStaging = (w, h) => {
    if (!staging || staging.width !== w || staging.height !== h) {
      if (typeof OffscreenCanvas !== 'undefined') staging = new OffscreenCanvas(w, h);
      else if (typeof document !== 'undefined') staging = Object.assign(document.createElement('canvas'), { width: w, height: h });
      else return null;
    }
    return staging;
  };
  const getDisplayCtx = () => {
    if (rasterOnly || !canvas) return null;
    if (!ctx2d) ctx2d = canvas.getContext('2d');
    return ctx2d;
  };
  const drawToTarget = (targetCtx, rgba, w, h, clipBounds) => {
    const img = new ImageData(new Uint8ClampedArray(rgba.buffer, rgba.byteOffset, rgba.byteLength), w, h);
    if (clipBounds) {
      const s = ensureStaging(w, h);
      if (s && s.getContext('2d') !== targetCtx) {
        s.getContext('2d').putImageData(img, 0, 0);
        targetCtx.save();
        targetCtx.clearRect(0, 0, w, h);
        targetCtx.beginPath();
        targetCtx.rect(clipBounds[0], clipBounds[1], clipBounds[2] - clipBounds[0], clipBounds[3] - clipBounds[1]);
        targetCtx.clip();
        targetCtx.drawImage(s, 0, 0);
        targetCtx.restore();
        return;
      }
      targetCtx.putImageData(img, 0, 0);
      const left = Math.max(0, Math.floor(clipBounds[0]));
      const top = Math.max(0, Math.floor(clipBounds[1]));
      const right = Math.min(w, Math.ceil(clipBounds[2]));
      const bottom = Math.min(h, Math.ceil(clipBounds[3]));
      if (top > 0) targetCtx.clearRect(0, 0, w, top);
      if (bottom < h) targetCtx.clearRect(0, bottom, w, h - bottom);
      if (left > 0) targetCtx.clearRect(0, top, left, Math.max(0, bottom - top));
      if (right < w) targetCtx.clearRect(right, top, w - right, Math.max(0, bottom - top));
    } else {
      targetCtx.putImageData(img, 0, 0);
    }
  };
  return {
    rasterBufferBytes: 0,
    presentationBufferBytes: 0,
    setPixels(rgba, w, h, clipBounds, present = true) {
      lastRGBA = rgba; lastW = w; lastH = h;
      this.rasterBufferBytes = rgba.byteLength;
      if (rasterOnly || !canvas) {
        stagedUnpresented = false;
        return;
      }
      if (!present) {
        const s = ensureStaging(w, h);
        if (s) {
          drawToTarget(s.getContext('2d'), rgba, w, h, clipBounds);
          stagedUnpresented = true;
          this.presentationBufferBytes = w * h * 4;
          return;
        }
      }
      stagedUnpresented = false;
      if (canvas.width !== w) canvas.width = w;
      if (canvas.height !== h) canvas.height = h;
      const ctx = getDisplayCtx();
      if (!ctx) return;
      drawToTarget(ctx, rgba, w, h, clipBounds);
      this.presentationBufferBytes = w * h * 4;
    },
    getPixels() {
      if (!rasterOnly && canvas) {
        if (stagedUnpresented && staging && staging.width && staging.height) {
          return new Uint8Array(staging.getContext('2d').getImageData(0, 0, staging.width, staging.height).data);
        }
        const ctx = getDisplayCtx();
        if (ctx && canvas.width && canvas.height) {
          return new Uint8Array(ctx.getImageData(0, 0, canvas.width, canvas.height).data);
        }
      }
      return lastRGBA;
    },
    getSize() { return [lastW, lastH]; },
    beginNative() {
      stagedUnpresented = false;
      const ctx = getDisplayCtx();
      return ctx;
    },
    nativeSnapshot() {
      const source = stagedUnpresented && staging && staging.width && staging.height ? staging : canvas;
      if (!source || !source.width || !source.height) return null;
      if (typeof source.transferToImageBitmap === 'function' && typeof OffscreenCanvas !== 'undefined') {
        const copy = new OffscreenCanvas(source.width, source.height);
        copy.getContext('2d').drawImage(source, 0, 0);
        return copy.transferToImageBitmap();
      }
      if (typeof OffscreenCanvas !== 'undefined') {
        const copy = new OffscreenCanvas(source.width, source.height);
        copy.getContext('2d').drawImage(source, 0, 0);
        return copy;
      }
      const copy = document.createElement('canvas');
      copy.width = source.width; copy.height = source.height;
      copy.getContext('2d').drawImage(source, 0, 0);
      return copy;
    },
    makeImageSnapshot() {
      const rgba = lastRGBA;
      const w = lastW, h = lastH;
      return {
        width: () => w,
        height: () => h,
        readPixels: () => rgba ? new Uint8Array(rgba) : null,
        delete() {},
      };
    },
    flush() {},
    flushDrawing() {
      if (!stagedUnpresented || !staging || !canvas) return;
      stagedUnpresented = false;
      if (canvas.width !== staging.width) canvas.width = staging.width;
      if (canvas.height !== staging.height) canvas.height = staging.height;
      const ctx = getDisplayCtx();
      if (!ctx) return;
      ctx.clearRect(0, 0, canvas.width, canvas.height);
      ctx.drawImage(staging, 0, 0);
    },
    dispose() { lastRGBA = null; staging = null; stagedUnpresented = false; },
  };
}

export class VelloRenderer {
  constructor(ck, canvas, {
    software = false,
    forceWebGL = false,
    rasterOnly = false,
    premultipliedRaster = false,
    clipToPage = false,
    nativeComposition = true,
    preferNativeSoftware = true,
    preserveDrawingBuffer = false,
    onPresent = () => {},
    onContextChange = () => {},
  } = {}) {
    this.ck = ck || { vello: true, HEAPU8: { byteLength: 0 } };
    this.canvas = canvas;
    this.rasterOnly = rasterOnly;
    this.premultipliedRaster = premultipliedRaster;
    this.clipToPage = clipToPage;
    this.allowNativeComposition = nativeComposition;
    this.onPresent = onPresent;
    this.onContextChange = onContextChange;
    this.transitions = new PageTransitions(this);
    this.backend = 'Vello CPU (WASM)';
    this.device = 'Pure-Rust Vello CPU';
    this.gr = null;
    this.gl = null;
    this.glCompositor = null;
    this.lost = false;
    this.frameCount = 0;
    this.generation = 0;
    this.list = null;
    this.velloSurface = null;
    this.images = new Map();
    this.imageBytes = new Map();
    this.commandCache = new Map();
    this.prepared = new WeakMap();
    this.geometryCache = new WeakMap();
    this.contentCache = new WeakMap();
    this.entries = new Set();
    this.owned = [];
    this.animatedNames = new Set();
    this.pictureBytes = 0;
    this.sceneRuns = [];
    this.staticTextures = new Map();
    this.staticTexturePool = new Map();
    this.staticTextureBytes = 0;
    this.layerTextures = new Map();
    this.layerTextureBytes = 0;
    this.pageBounds = null;
    this.opaqueRect = null;
    this.revealContents = new WeakMap();
    this.nativeComposition = false;
    this._mediaCanvas = null;

    if (!software && !rasterOnly && canvas) {
      const comp = WebGL2LayerCompositor.create(canvas, {
        preserveDrawingBuffer,
        allowSoftwareGL: forceWebGL,
        onContextChange: (ready) => {
          this.lost = !ready;
          if (ready) this.velloSurface?.reset_gpu_textures?.();
          onContextChange(ready);
        },
      });
      if (comp) {
        this.glCompositor = comp;
        this.gl = comp.gl;
        this.gr = { velloWebGL2: true };
        this.backend = comp.backend;
        this.device = comp.device;
        this.surface = {
          isWebGL: true,
          rasterBufferBytes: 0,
          presentationBufferBytes: 0,
          getPixels: () => comp.readPixelsUnpremul(),
          nativeSnapshot: () => comp.nativeSnapshot(),
          drawTransitionCanvas: (src, w, h, bounds) => comp.drawBitmapSource(src, w, h, bounds, 1.0, true),
          drawFade: (from, to, w, h, bounds, progress) => {
            if (progress <= 0) {
              comp.drawBitmapSource(from, w, h, bounds, 1.0, true);
            } else if (progress >= 1) {
              comp.drawBitmapSource(to, w, h, bounds, 1.0, true);
            } else {
              comp.drawBitmapSource(from, w, h, bounds, 1.0 - progress, true);
              comp.drawBitmapSource(to, w, h, bounds, progress, false);
            }
          },
          flush() {},
          dispose: () => comp.dispose(),
        };
      }
    }
    if (!this.glCompositor) {
      this.surface = makeSurfaceWrapper(canvas, rasterOnly);
    }
  }

  get textureAllocated() { return this.glCompositor?.textureAllocated ?? 0; }
  get textureReleased() { return this.glCompositor?.textureReleased ?? 0; }
  get textureImages() { return this.glCompositor?.textures.size ?? 0; }

  _requireVello() {
    if (!velloRuntime?.VelloSurface) {
      throw Error('Vello WASM runtime not initialized');
    }
    return velloRuntime;
  }

  async install(list, readResource, generation = this.generation + 1, navigation = null) {
    const rt = this._requireVello();
    if (navigation) this.transitions.navigate(list, navigation);
    this.clearCommands();
    this.list = list;
    this.generation = generation;
    this.imageBytes = new Map();
    this.images = new Map();
    for (const [id, r] of Object.entries(list.resources || {})) {
      const bytes = r.data?.length ? (r.data instanceof Uint8Array ? r.data : new Uint8Array(r.data)) : await readResource(id);
      if (bytes) {
        const u8 = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
        rt.register_render_resource(id, u8);
        if (r.mime?.startsWith('image/')) {
          this.imageBytes.set(id, u8);
          this.images.set(id, { id, bytes: u8, mime: r.mime, encodeToBytes: () => u8 });
        }
      }
    }
    this.velloSurface = new rt.VelloSurface(strippedListJSON(list));
    this.animatedNames = new Set(
      Object.values(list.animation || {}).flatMap(t => (t.steps || []).flatMap(s => s.clips.map(c => c.target)))
    );
  }

  async update(update, readResource, generation = this.generation + 1) {
    const rt = this._requireVello();
    if (!this.velloSurface || !this.list) {
      throw Error('Cannot update before install');
    }
    if (update.resources) {
      for (const [id, r] of Object.entries(update.resources)) {
        const bytes = r.data?.length ? (r.data instanceof Uint8Array ? r.data : new Uint8Array(r.data)) : await readResource(id);
        if (bytes) {
          const u8 = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
          rt.register_render_resource(id, u8);
          if (r.mime?.startsWith('image/')) {
            this.imageBytes.set(id, u8);
            this.images.set(id, { id, bytes: u8, mime: r.mime, encodeToBytes: () => u8 });
          }
        }
      }
    }
    const strippedUpdate = update.resources
      ? {
          ...update,
          resources: Object.fromEntries(
            Object.entries(update.resources).map(([id, r]) => [
              id,
              { mime: r.mime, data: [], fontIndex: r.fontIndex ?? null, family: r.family ?? null },
            ])
          ),
        }
      : update;
    this.velloSurface.update(JSON.stringify(strippedUpdate));
    this.list = applyDisplayUpdate(this.list, update);
    this.generation = generation;
  }

  setMediaFrames(frames) {
    if (!frames?.length || !this.velloSurface) return;
    for (const frame of frames) {
      try {
        const bmp = frame.bitmap;
        if (!bmp || !bmp.width || !bmp.height) continue;
        if (!this._mediaCanvas || this._mediaCanvas.width !== bmp.width || this._mediaCanvas.height !== bmp.height) {
          this._mediaCanvas = typeof OffscreenCanvas !== 'undefined'
            ? new OffscreenCanvas(bmp.width, bmp.height)
            : Object.assign(document.createElement('canvas'), { width: bmp.width, height: bmp.height });
        }
        const ctx = this._mediaCanvas.getContext('2d', { willReadFrequently: true });
        ctx.clearRect(0, 0, bmp.width, bmp.height);
        ctx.drawImage(bmp, 0, 0);
        const rgba = ctx.getImageData(0, 0, bmp.width, bmp.height).data;
        this.velloSurface.set_media_frame(
          frame.resource,
          bmp.width,
          bmp.height,
          new Uint8Array(rgba.buffer, rgba.byteOffset, rgba.byteLength)
        );
      } finally {
        frame.bitmap?.close?.();
      }
    }
  }

  prepare(node) {
    let cached = this.prepared.get(node);
    if (cached) return cached;
    cached = {
      bounds: localBoundsJS(node),
      matrix: matrix(node.transform || [1, 0, 0, 1, 0, 0]),
      hasEffects: (node.effects?.length || 0) > 0,
      dynamicChildren: false,
      cost: 1,
      uid: 0,
      picture: null,
    };
    this.prepared.set(node, cached);
    return cached;
  }

  ensureSurface(width, height) {
    if (!this.rasterOnly && this.canvas && (this.canvas.width !== width || this.canvas.height !== height)) {
      this.canvas.width = width;
      this.canvas.height = height;
    }
  }

  render(
    viewport,
    width,
    height,
    states = {},
    generation = this.generation,
    allowSkip = false,
    cacheStatic = allowSkip,
    cacheLayers = allowSkip,
    preparing = false,
    effectsOnly = null,
    present = true
  ) {
    if (generation !== this.generation) return false;
    if (!this.velloSurface) throw Error('Renderer has no installed scene');
    if (!Number.isSafeInteger(width) || !Number.isSafeInteger(height) || width <= 0 || height <= 0 || !Number.isSafeInteger(width * height * 4)) {
      throw Error('Invalid viewport');
    }
    const start = performance.now();
    this.pageBounds = this.clipToPage
      ? [
          (-viewport[0] * width) / (viewport[2] - viewport[0]),
          (-viewport[1] * height) / (viewport[3] - viewport[1]),
          ((this.list.width - viewport[0]) * width) / (viewport[2] - viewport[0]),
          ((this.list.height - viewport[1]) * height) / (viewport[3] - viewport[1]),
        ]
      : null;
    this.opaqueRect = effectsOnly === null ? opaquePageRect(this.list, states, viewport, width, height) : null;
    const statesJSON = states && Object.keys(states).length ? JSON.stringify(states) : '{}';
    if (this.glCompositor && !this.lost && effectsOnly === null && typeof this.velloSurface.plan_gpu_frame === 'function') {
      const planJson = this.velloSurface.plan_gpu_frame(
        viewport[0],
        viewport[1],
        viewport[2],
        viewport[3],
        width,
        height,
        statesJSON
      );
      const plan = JSON.parse(planJson);
      this.glCompositor.renderPlan(plan, this.velloSurface, this.clipToPage ? this.pageBounds : null);
      this.frameCount++;
      if (present) this.onPresent?.();
      const rasterMs = performance.now() - start;
      return {
        backend: this.backend,
        device: this.device,
        rasterMs,
        gpuMs: this.glCompositor.lastGpuMs,
        frameCount: this.frameCount,
        cacheBytes: this.glCompositor.textureBytes,
        staticTextureBytes: this.glCompositor.textureBytes,
        layerTextureBytes: 0,
        gpuUploads: plan.uploads.length,
        gpuDraws: plan.draws.length,
        resourceStats: {
          rasterBufferBytes: 0,
          presentationBufferBytes: this.glCompositor.textureBytes,
        },
      };
    }

    const rgba = effectsOnly === null
      ? this.velloSurface.render(viewport[0], viewport[1], viewport[2], viewport[3], width, height, statesJSON)
      : this.velloSurface.render_effects_only(viewport[0], viewport[1], viewport[2], viewport[3], width, height, !!effectsOnly);

    this.surface.setPixels(rgba, width, height, this.clipToPage ? this.pageBounds : null, present);
    this.frameCount++;
    if (present) this.onPresent?.();
    const rasterMs = performance.now() - start;
    return {
      backend: this.backend,
      device: this.device,
      rasterMs,
      frameCount: this.frameCount,
      cacheBytes: 0,
      staticTextureBytes: 0,
      layerTextureBytes: 0,
      resourceStats: {
        rasterBufferBytes: rgba.byteLength,
        presentationBufferBytes: this.surface.presentationBufferBytes,
      },
    };
  }

  readPixels() {
    const px = this.surface.getPixels();
    return px ? new Uint8Array(px) : null;
  }

  encodeImage(pixels, width, height, format = 'png', quality = 90) {
    const rt = this._requireVello();
    if (format === 'png') {
      return rt.encode_png_bytes(width, height, pixels);
    }
    // JPEG encoding via browser OffscreenCanvas when requested.
    return (async () => {
      const c = new OffscreenCanvas(width, height);
      const ctx = c.getContext('2d');
      ctx.putImageData(new ImageData(new Uint8ClampedArray(pixels.buffer, pixels.byteOffset, pixels.byteLength), width, height), 0, 0);
      const blob = await c.convertToBlob({ type: 'image/jpeg', quality: Math.max(0.01, Math.min(1, quality / 100)) });
      return new Uint8Array(await blob.arrayBuffer());
    })();
  }

  *layerTasks() {}
  *sceneTasks() {}
  async prepareTasks(work, cancelled = () => false, pause = () => 0) {
    let tiles = 0;
    const started = performance.now();
    this.activePreparation = true;
    try {
      while (true) {
        if (cancelled()) {
          work.return?.();
          return { complete: false, cancelled: true, tiles, drawMs: performance.now() - started, gpuWaitMs: 0 };
        }
        const step = work.next();
        if (step.done) {
          return { complete: true, cancelled: false, tiles, drawMs: performance.now() - started, gpuWaitMs: 0 };
        }
        tiles++;
        const waitMs = pause(step.value) || 0;
        if (waitMs > 0) {
          await new Promise(resolve => {
            let timer;
            const done = () => {
              clearTimeout(timer);
              if (this.preparationWake === done) this.preparationWake = null;
              resolve();
            };
            this.preparationWake = done;
            timer = setTimeout(done, waitMs);
          });
        }
      }
    } finally {
      this.preparationWake = null;
      this.activePreparation = false;
    }
  }
  interruptPreparationWait() {
    this.preparationWake?.();
  }
  async completeResources() {}
  async completeFrame() { return true; }
  clearStaticTextures() { this.staticTextures.clear(); this.staticTextureBytes = 0; }
  clearLayerTextures() { this.layerTextures.clear(); this.layerTextureBytes = 0; }
  clearCommands() {
    if (this.velloSurface) {
      try { this.velloSurface.free(); } catch {}
      this.velloSurface = null;
    }
    this.glCompositor?.clearTextures();
    this.prepared = new WeakMap();
    this.commandCache.clear();
  }
  releaseImage() {}
  trim() {
    this.velloSurface?.set_cache_budget?.(0);
  }
  dispose() {
    this.transitions.dispose();
    this.clearCommands();
    this.images.clear();
    this.imageBytes.clear();
    this.surface?.dispose();
    if (this.canvas) { this.canvas.width = 1; this.canvas.height = 1; }
  }
}
