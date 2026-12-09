<script setup>
import { ref, computed, watch, onMounted, onBeforeUnmount } from 'vue';
import AppIcon from './AppIcon.vue';
import { invoke, unpackBinaryFrame, fetchPageThumbnailUrl } from '../lib/ipc.js';
import { loadWebGLCompositor } from '../lib/runtime-staged.js';

const props = defineProps({
  summary: { type: Object, default: null },
  activePage: { type: Number, default: 0 },
});

const emit = defineEmits(['select-page', 'hit-object', 'sync-audience']);

const stageRef = ref(null);
const viewportRef = ref(null);
const canvasRef = ref(null);
const rulerTopRef = ref(null);
const rulerLeftRef = ref(null);

const showRulers = ref(true);
const showGrid = ref(true);
const showChecker = ref(false);
const resMode = ref('auto'); // 'auto' | '1920' | '3840'
const zoomMode = ref('fit'); // 'fit' | number
const panX = ref(0);
const panY = ref(0);
const mouseMm = ref(null);
const activeHit = ref(null);
const perfHud = ref({ backend: 'WebGL2', perf: '--', vram: '--' });

// Animation timeline state
const playing = ref(false);
const animTime = ref(0);
const speed = ref(1);
const loopAnim = ref(true);

// Multi-page real thumbnail URLs
const thumbs = ref({});

let compositor = null;
let softwareFallback = false;
let busy = false;
let pendingReq = null;
let lastRenderedPage = -1;
let lastRenderedRev = -1;
let hitTimer = null;
let animRaf = 0;
let lastRafTs = 0;
let resizeObs = null;

const currentPage = computed(() => props.summary?.pages?.[props.activePage] || null);
const pages = computed(() => props.summary?.pages || []);
const pageW = computed(() => Math.max(1, currentPage.value?.width || 320));
const pageH = computed(() => Math.max(1, currentPage.value?.height || 180));
const hasAnim = computed(() => Boolean(currentPage.value?.hasAnimation && currentPage.value?.duration > 0));
const duration = computed(() => currentPage.value?.duration || 0);

const stageSize = ref({ w: 680, h: 480 });

function effectiveScale() {
  if (zoomMode.value !== 'fit') return zoomMode.value;
  const rulerPad = showRulers.value ? 26 : 0;
  const availW = Math.max(160, stageSize.value.w - rulerPad - 40);
  const availH = Math.max(120, stageSize.value.h - rulerPad - 76);
  const baseW = 960;
  const baseH = baseW * (pageH.value / pageW.value);
  return Math.min(availW / baseW, availH / baseH);
}

const viewportStyle = computed(() => {
  const baseW = 960;
  const baseH = baseW * (pageH.value / pageW.value);
  const s = effectiveScale();
  return {
    width: `${Math.round(baseW)}px`,
    height: `${Math.round(baseH)}px`,
    transform: `translate(${panX.value}px, ${panY.value}px) scale(${s})`,
  };
});

const zoomText = computed(() => `${Math.round(effectiveScale() * 100)}%`);

function formatTime(sec) {
  const s = Math.max(0, sec);
  const mm = String(Math.floor(s / 60)).padStart(2, '0');
  const rem = (s % 60).toFixed(3).padStart(6, '0');
  return `${mm}:${rem}`;
}

function drawRulers() {
  if (!showRulers.value || !stageRef.value || !viewportRef.value) return;
  const stageRect = stageRef.value.getBoundingClientRect();
  const vpRect = viewportRef.value.getBoundingClientRect();
  const dpr = window.devicePixelRatio || 1;
  const style = getComputedStyle(document.body);
  const tickColor = style.getPropertyValue('--subtle').trim() || '#7c8996';
  const pxPerMm = vpRect.width / pageW.value;
  if (!Number.isFinite(pxPerMm) || pxPerMm <= 0.1) return;

  const stepMm = pxPerMm < 1.2 ? 50 : pxPerMm < 2.8 ? 20 : pxPerMm < 6 ? 10 : 5;

  // Top horizontal ruler
  const topCanvas = rulerTopRef.value;
  if (topCanvas) {
    const w = Math.max(1, Math.round(stageRect.width));
    topCanvas.width = Math.round(w * dpr);
    topCanvas.height = Math.round(22 * dpr);
    const ctx = topCanvas.getContext('2d');
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, 22);
    ctx.strokeStyle = tickColor;
    ctx.fillStyle = tickColor;
    ctx.font = '10px ui-monospace, monospace';
    ctx.globalAlpha = 0.72;
    const originX = vpRect.left - stageRect.left;
    const startMm = Math.floor((-originX) / pxPerMm / stepMm) * stepMm;
    const endMm = Math.ceil((w - originX) / pxPerMm / stepMm) * stepMm;
    for (let mm = startMm; mm <= endMm; mm += stepMm) {
      const x = Math.round(originX + mm * pxPerMm) + 0.5;
      if (x < 22 || x > w) continue;
      ctx.beginPath();
      ctx.moveTo(x, 12);
      ctx.lineTo(x, 22);
      ctx.stroke();
      ctx.fillText(String(mm), x + 3, 10);
    }
  }

  // Left vertical ruler
  const leftCanvas = rulerLeftRef.value;
  if (leftCanvas) {
    const h = Math.max(1, Math.round(stageRect.height));
    leftCanvas.width = Math.round(22 * dpr);
    leftCanvas.height = Math.round(h * dpr);
    const ctx = leftCanvas.getContext('2d');
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, 22, h);
    ctx.strokeStyle = tickColor;
    ctx.fillStyle = tickColor;
    ctx.font = '10px ui-monospace, monospace';
    ctx.globalAlpha = 0.72;
    const originY = vpRect.top - stageRect.top;
    const startMm = Math.floor((-originY) / pxPerMm / stepMm) * stepMm;
    const endMm = Math.ceil((h - originY) / pxPerMm / stepMm) * stepMm;
    for (let mm = startMm; mm <= endMm; mm += stepMm) {
      const y = Math.round(originY + mm * pxPerMm) + 0.5;
      if (y < 22 || y > h) continue;
      ctx.beginPath();
      ctx.moveTo(12, y);
      ctx.lineTo(22, y);
      ctx.stroke();
      ctx.save();
      ctx.translate(10, y - 3);
      ctx.rotate(-Math.PI / 2);
      ctx.fillText(String(mm), 0, 0);
      ctx.restore();
    }
  }
}

function targetResolution(overrideWidth = null) {
  const aspect = pageW.value / pageH.value;
  let w;
  if (overrideWidth) w = overrideWidth;
  else if (resMode.value === '3840') w = 3840;
  else if (resMode.value === '1920') w = 1920;
  else {
    const r = stageRef.value?.getBoundingClientRect();
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    w = Math.max(960, Math.min(3840, Math.round((r?.width || 960) * dpr)));
  }
  const h = Math.max(64, Math.round(w / aspect));
  return { width: w, height: h };
}

async function renderNow({ pageIndex = props.activePage, timeSec = animTime.value, resetTextures = false, overrideWidth = null } = {}) {
  if (!compositor || !currentPage.value) return null;
  if (busy) {
    return new Promise((resolve) => {
      const carryReset = Boolean(pendingReq?.resetTextures || resetTextures);
      if (pendingReq?.resolve) pendingReq.resolve(null);
      pendingReq = { pageIndex, timeSec, resetTextures: carryReset, overrideWidth, resolve };
    });
  }
  busy = true;
  try {
    const { width, height } = targetResolution(overrideWidth);
    const rev = props.summary?.revision ?? -1;
    const needReset = resetTextures || pageIndex !== lastRenderedPage || rev !== lastRenderedRev;
    const t0 = performance.now();
    const buf = await invoke('render_frame_packed', {
      label: 'studio',
      pageIndex,
      width,
      height,
      timeSec,
      resetTextures: needReset,
    });
    const tRecv = performance.now();
    const frame = unpackBinaryFrame(buf);
    const tGpu = performance.now();
    compositor.renderPlan(frame.plan, {
      gpu_upload_bytes: (i) => frame.byteArrays[i],
      clear_gpu_uploads: () => {},
    });
    compositor.gl.flush();
    lastRenderedPage = pageIndex;
    lastRenderedRev = frame.revision;
    const tEnd = performance.now();
    const totalMs = tEnd - t0;
    const fps = 1000 / Math.max(0.1, totalMs);
    const vramMiB = compositor.textureBytes / 1048576;
    perfHud.value = {
      backend: `${compositor.backend}${softwareFallback ? ' (SW)' : ''}`,
      perf: `${width}×${height} · ${totalMs.toFixed(1)} ms (${fps.toFixed(0)} FPS)`,
      vram: `VRAM ${vramMiB.toFixed(1)} MiB`,
    };
    requestAnimationFrame(drawRulers);
    return {
      width,
      height,
      totalMs,
      sampleMs: frame.sampleMs,
      planMs: frame.planMs,
      packMs: frame.packMs,
      ipcMs: Math.max(0, (tRecv - t0) - frame.sampleMs - frame.planMs - frame.packMs),
      gpuMs: tEnd - tGpu,
      quads: frame.plan.draws?.length || 0,
      vramMiB,
      revision: frame.revision,
    };
  } finally {
    busy = false;
    if (pendingReq) {
      const next = pendingReq;
      pendingReq = null;
      renderNow(next).then(next.resolve);
    }
  }
}

async function refreshThumbnails() {
  if (!props.summary?.pages?.length || props.summary.pages.length <= 1) return;
  const rev = props.summary.revision;
  for (const p of props.summary.pages) {
    try {
      const url = await fetchPageThumbnailUrl(rev, p.index, 320);
      thumbs.value = { ...thumbs.value, [`${rev}:${p.index}`]: url };
    } catch {}
  }
}

// Pan / Click-to-Source / Wheel Zoom / Live mm coords
let dragging = false;
let moved = false;
let startX = 0;
let startY = 0;
let baseX = 0;
let baseY = 0;

function onPointerDown(e) {
  if (e.button !== 0 || e.target.closest('.float-hud')) return;
  dragging = true;
  moved = false;
  startX = e.clientX;
  startY = e.clientY;
  baseX = panX.value;
  baseY = panY.value;
  stageRef.value?.setPointerCapture(e.pointerId);
}

function onPointerMove(e) {
  if (viewportRef.value) {
    const r = viewportRef.value.getBoundingClientRect();
    if (r.width > 0 && r.height > 0 && e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom) {
      mouseMm.value = {
        x: ((e.clientX - r.left) / r.width) * pageW.value,
        y: ((e.clientY - r.top) / r.height) * pageH.value,
      };
    } else {
      mouseMm.value = null;
    }
  }
  if (!dragging) return;
  const dx = e.clientX - startX;
  const dy = e.clientY - startY;
  if (Math.hypot(dx, dy) > 4) moved = true;
  panX.value = baseX + dx;
  panY.value = baseY + dy;
  requestAnimationFrame(drawRulers);
}

async function onPointerUp(e) {
  if (!dragging) return;
  dragging = false;
  if (!moved && viewportRef.value) {
    const r = viewportRef.value.getBoundingClientRect();
    if (e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom) {
      const xMm = ((e.clientX - r.left) / r.width) * pageW.value;
      const yMm = ((e.clientY - r.top) / r.height) * pageH.value;
      try {
        const hit = await invoke('hit_test', { pageIndex: props.activePage, xMm, yMm });
        if (hit) {
          activeHit.value = hit;
          clearTimeout(hitTimer);
          hitTimer = setTimeout(() => { activeHit.value = null; }, 2600);
          emit('hit-object', hit);
        }
      } catch {}
    }
  }
}

function onWheel(e) {
  if (!e.ctrlKey && !e.metaKey) return;
  e.preventDefault();
  const factor = e.deltaY < 0 ? 1.15 : 1 / 1.15;
  zoomMode.value = Math.max(0.15, Math.min(6, effectiveScale() * factor));
  requestAnimationFrame(drawRulers);
}

function zoomStep(mult) {
  zoomMode.value = Math.max(0.15, Math.min(6, effectiveScale() * mult));
  requestAnimationFrame(drawRulers);
}

function resetView() {
  zoomMode.value = 'fit';
  panX.value = 0;
  panY.value = 0;
  requestAnimationFrame(drawRulers);
}

// Animation controls
function togglePlay() {
  if (!hasAnim.value) return;
  playing.value = !playing.value;
  if (playing.value) {
    lastRafTs = performance.now();
    animRaf = requestAnimationFrame(animLoop);
  } else if (animRaf) {
    cancelAnimationFrame(animRaf);
    animRaf = 0;
  }
}

function stepFrame(delta) {
  if (!hasAnim.value) return;
  playing.value = false;
  const next = animTime.value + delta * (1 / 60);
  animTime.value = Math.max(0, Math.min(duration.value, next));
  renderNow({ timeSec: animTime.value });
}

function onSeekInput(e) {
  animTime.value = Number(e.target.value);
  renderNow({ timeSec: animTime.value });
  emit('sync-audience', { pageIndex: props.activePage, timeSec: animTime.value, playing: playing.value });
}

function animLoop(now) {
  if (!playing.value || !hasAnim.value) return;
  const dt = ((now - lastRafTs) / 1000) * speed.value;
  lastRafTs = now;
  let next = animTime.value + dt;
  if (next >= duration.value) {
    if (loopAnim.value) next = next % duration.value;
    else { next = duration.value; playing.value = false; }
  }
  animTime.value = next;
  renderNow({ timeSec: animTime.value });
  emit('sync-audience', { pageIndex: props.activePage, timeSec: animTime.value, playing: playing.value });
  if (playing.value) animRaf = requestAnimationFrame(animLoop);
}

watch(() => [props.summary?.revision, props.activePage], async () => {
  if (animTime.value > duration.value) animTime.value = 0;
  await renderNow({ pageIndex: props.activePage, timeSec: animTime.value });
});

watch(() => props.summary?.revision, () => {
  refreshThumbnails();
});

watch(resMode, () => renderNow());
watch(showRulers, () => requestAnimationFrame(drawRulers));

onMounted(async () => {
  const WebGL2LayerCompositor = await loadWebGLCompositor();
  const onContextChange = (restored) => {
    if (restored) {
      lastRenderedPage = -1;
      lastRenderedRev = -1;
      renderNow({ resetTextures: true });
    }
  };
  compositor = WebGL2LayerCompositor.create(canvasRef.value, { preserveDrawingBuffer: false, allowSoftwareGL: false, onContextChange });
  if (!compositor) {
    compositor = WebGL2LayerCompositor.create(canvasRef.value, { preserveDrawingBuffer: false, allowSoftwareGL: true, onContextChange });
    softwareFallback = true;
  }
  perfHud.value.backend = compositor ? `${compositor.backend}${softwareFallback ? ' (SW)' : ''}` : 'WebGL2 不可用';
  const syncStageSize = () => {
    const r = stageRef.value?.getBoundingClientRect();
    if (r && r.width > 0 && r.height > 0) {
      stageSize.value = { w: r.width, h: r.height };
    }
    requestAnimationFrame(drawRulers);
  };
  resizeObs = new ResizeObserver(syncStageSize);
  if (stageRef.value) {
    resizeObs.observe(stageRef.value);
    syncStageSize();
  }
  if (currentPage.value) {
    await renderNow();
    refreshThumbnails();
  }
});

onBeforeUnmount(() => {
  if (animRaf) cancelAnimationFrame(animRaf);
  if (hitTimer) clearTimeout(hitTimer);
  resizeObs?.disconnect();
  compositor?.dispose?.();
  compositor = null;
});

defineExpose({
  renderNow,
  getCompositor: () => compositor,
  isSoftwareFallback: () => softwareFallback,
  zoomStep,
  resetView,
  toggleGrid: () => { showGrid.value = !showGrid.value; },
  toggleRulers: () => { showRulers.value = !showRulers.value; },
});
</script>

<template>
  <section class="preview-pane">
    <!-- Pane Header -->
    <div class="pv-head">
      <AppIcon name="preview" :size="14" class="muted-ic" />
      <span class="pv-label">物理画布</span>
      <span class="pv-sub" v-if="currentPage">{{ currentPage.width.toFixed(1) }} × {{ currentPage.height.toFixed(1) }} mm</span>
      <span class="spacer" />
      <span class="pv-live"><span class="live-dot" />实时预览</span>
      <span class="pv-perf">{{ perfHud.perf }}</span>
    </div>

    <!-- Stage with Physical Rulers -->
    <div
      class="stage"
      ref="stageRef"
      :class="{ 'with-grid': showGrid, 'with-rulers': showRulers }"
      @pointerdown="onPointerDown"
      @pointermove="onPointerMove"
      @pointerup="onPointerUp"
      @pointercancel="dragging = false"
      @wheel="onWheel"
    >
      <div v-if="showRulers" class="ruler-corner">mm</div>
      <canvas v-if="showRulers" ref="rulerTopRef" class="ruler-top" />
      <canvas v-if="showRulers" ref="rulerLeftRef" class="ruler-left" />

      <div
        class="viewport"
        ref="viewportRef"
        :class="{ checker: showChecker }"
        :style="viewportStyle"
      >
        <canvas ref="canvasRef" />
        <div
          v-if="activeHit"
          class="hit-box"
          :style="{
            left: `${(activeHit.x / pageW) * 100}%`,
            top: `${(activeHit.y / pageH) * 100}%`,
            width: `${(activeHit.width / pageW) * 100}%`,
            height: `${(activeHit.height / pageH) * 100}%`,
          }"
        >
          <span class="hit-badge">
            {{ activeHit.label }} · {{ activeHit.width.toFixed(1) }}×{{ activeHit.height.toFixed(1) }} mm · L{{ activeHit.line }}
          </span>
        </div>
      </div>

      <!-- Mouse Physical Coords -->
      <div v-if="mouseMm" class="mm-coords">
        X {{ mouseMm.x.toFixed(1) }} mm · Y {{ mouseMm.y.toFixed(1) }} mm
      </div>

      <!-- Floating Frosted Canvas HUD Pill -->
      <div class="float-hud">
        <button class="hud-btn" @click="zoomStep(1 / 1.2)" title="缩小"><AppIcon name="minus" :size="13" /></button>
        <span class="hud-zoom">{{ zoomText }}</span>
        <button class="hud-btn" @click="zoomStep(1.2)" title="放大"><AppIcon name="plus" :size="13" /></button>
        <button class="hud-btn text" @click="resetView">适配</button>
        <span class="hud-sep" />
        <button class="hud-btn" :class="{ active: showRulers }" @click="showRulers = !showRulers" title="毫米标尺">
          <AppIcon name="ruler" :size="13" />
        </button>
        <button class="hud-btn" :class="{ active: showGrid }" @click="showGrid = !showGrid" title="参考点阵网格">
          <AppIcon name="grid" :size="13" />
        </button>
        <button class="hud-btn" :class="{ active: showChecker }" @click="showChecker = !showChecker" title="透明棋盘格">
          <AppIcon name="checker" :size="13" />
        </button>
        <span class="hud-sep" />
        <select v-model="resMode" class="hud-select" title="渲染分辨率">
          <option value="auto">Auto</option>
          <option value="1920">1080p</option>
          <option value="3840">4K</option>
        </select>
      </div>
    </div>

    <!-- Real Rendered Multi-Page Thumbnail Filmstrip -->
    <div v-if="pages.length > 1" class="filmstrip">
      <div class="film-head">
        <span>幻灯片</span>
        <span class="film-cnt">{{ String(pages.length).padStart(2, '0') }}</span>
      </div>
      <div class="film-scroll">
        <button
          v-for="p in pages"
          :key="p.index"
          class="film-card"
          :class="{ active: p.index === activePage }"
          @click="emit('select-page', p.index)"
        >
          <div class="film-thumb">
            <img v-if="thumbs[`${summary.revision}:${p.index}`]" :src="thumbs[`${summary.revision}:${p.index}`]" :alt="p.name" />
            <div v-else class="film-ph">{{ p.index + 1 }}</div>
          </div>
          <div class="film-foot">
            <span class="film-num">{{ String(p.index + 1).padStart(2, '0') }}</span>
            <span class="film-name">{{ p.name }}</span>
            <span v-if="p.pageTransition?.name" class="film-tr">{{ p.pageTransition.name }}</span>
          </div>
        </button>
      </div>
    </div>

    <!-- Upgraded Animation Timeline -->
    <div v-if="hasAnim" class="timeline">
      <div class="tl-controls">
        <button class="btn ghost icon-only" @click="stepFrame(-1)" title="上一帧 (-1/60s)"><AppIcon name="step-back" :size="13" /></button>
        <button class="btn primary icon-only" @click="togglePlay" :title="playing ? '暂停' : '播放'">
          <AppIcon :name="playing ? 'pause' : 'play'" :size="13" />
        </button>
        <button class="btn ghost icon-only" @click="stepFrame(1)" title="下一帧 (+1/60s)"><AppIcon name="step-fwd" :size="13" /></button>
        <span class="tl-clock">{{ formatTime(animTime) }} <span class="tl-dur">/ {{ formatTime(duration) }}</span></span>
        <input class="tl-slider" type="range" min="0" :max="duration" step="0.016" :value="animTime" @input="onSeekInput" />
        <div class="speed-group">
          <button v-for="s in [0.5, 1, 2]" :key="s" class="spd-btn" :class="{ active: speed === s }" @click="speed = s">{{ s }}×</button>
        </div>
        <button class="btn ghost icon-only" :class="{ active: loopAnim }" @click="loopAnim = !loopAnim" title="循环播放">
          <AppIcon name="loop" :size="13" />
        </button>
      </div>
    </div>
  </section>
</template>

<style scoped>
.preview-pane {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-width: 0;
  min-height: 0;
  background: var(--stage-bg);
  border-left: 1px solid var(--line);
}

.pv-head {
  height: 35px;
  display: flex;
  align-items: center;
  gap: 7px;
  padding: 0 12px;
  background: var(--panel);
  border-bottom: 1px solid var(--line);
  font-size: 12px;
  user-select: none;
}
.muted-ic { color: var(--subtle); }
.pv-label { font-weight: 600; color: var(--text); }
.pv-sub { font: 11px/1 var(--mono); color: var(--subtle); }
.spacer { flex: 1; }
.pv-live { display: inline-flex; align-items: center; gap: 5px; font-size: 11.5px; color: var(--brand-text); }
.live-dot { width: 6px; height: 6px; border-radius: 50%; background: var(--highlight); }
.pv-perf { font: 11px/1 var(--mono); color: var(--subtle); margin-left: 6px; }

.stage {
  flex: 1;
  min-height: 0;
  position: relative;
  overflow: hidden;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: grab;
  background: var(--stage-bg);
}
.stage:active { cursor: grabbing; }
.stage.with-rulers {
  padding-top: 22px;
  padding-left: 22px;
  padding-bottom: 36px;
}
.stage.with-grid {
  background-image: radial-gradient(circle at 1px 1px, rgba(148, 163, 184, 0.16) 1px, transparent 0);
  background-size: 20px 20px;
}

.ruler-corner {
  position: absolute;
  top: 0;
  left: 0;
  width: 22px;
  height: 22px;
  background: var(--panel);
  border-right: 1px solid var(--line);
  border-bottom: 1px solid var(--line);
  font: 9px/22px var(--mono);
  text-align: center;
  color: var(--subtle);
  z-index: 6;
  user-select: none;
}
.ruler-top {
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 22px;
  background: var(--panel);
  border-bottom: 1px solid var(--line);
  pointer-events: none;
  z-index: 5;
}
.ruler-left {
  position: absolute;
  top: 0;
  left: 0;
  width: 22px;
  height: 100%;
  background: var(--panel);
  border-right: 1px solid var(--line);
  pointer-events: none;
  z-index: 5;
}

.viewport {
  position: relative;
  flex-shrink: 0;
  transform-origin: center center;
  box-shadow: 0 18px 50px rgba(0, 0, 0, 0.35), 0 0 0 1px var(--line-strong);
  border-radius: 3px;
  overflow: visible;
  background: #ffffff;
}
.viewport.checker {
  background-image: linear-gradient(45deg, #cbd5e1 25%, transparent 25%), linear-gradient(-45deg, #cbd5e1 25%, transparent 25%), linear-gradient(45deg, transparent 75%, #cbd5e1 75%), linear-gradient(-45deg, transparent 75%, #cbd5e1 75%);
  background-size: 16px 16px;
  background-position: 0 0, 0 8px, 8px -8px, -8px 0;
  background-color: #f1f5f9;
}
.viewport canvas { display: block; width: 100%; height: 100%; border-radius: 3px; }

.hit-box {
  position: absolute;
  border: 2px solid var(--brand);
  background: rgba(16, 164, 127, 0.1);
  pointer-events: none;
  border-radius: 2px;
}
.hit-badge {
  position: absolute;
  top: -24px;
  left: 0;
  padding: 2px 7px;
  border-radius: 5px;
  background: var(--brand);
  color: #fff;
  font: 11px/1.3 var(--mono);
  white-space: nowrap;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
}

.mm-coords {
  position: absolute;
  right: 12px;
  bottom: 54px;
  font: 11px/1.2 var(--mono);
  color: var(--subtle);
  padding: 3px 7px;
  border-radius: 5px;
  background: var(--panel);
  border: 1px solid var(--line);
  pointer-events: none;
}

.float-hud {
  position: absolute;
  bottom: 12px;
  left: 50%;
  transform: translateX(-50%);
  display: inline-flex;
  align-items: center;
  gap: 3px;
  height: 34px;
  padding: 0 8px;
  border-radius: 99px;
  background: rgba(21, 25, 33, 0.86);
  backdrop-filter: blur(12px);
  border: 1px solid var(--line-strong);
  box-shadow: var(--shadow);
  color: #e8ecef;
  z-index: 10;
  user-select: none;
  white-space: nowrap;
}
body.theme-light .float-hud {
  background: rgba(255, 255, 255, 0.9);
  color: #1c272c;
}
.hud-btn {
  width: 24px;
  height: 24px;
  flex-shrink: 0;
  border-radius: 6px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: inherit;
  opacity: 0.8;
  white-space: nowrap;
}
.hud-btn.text { width: auto; padding: 0 8px; font-size: 11.5px; }
.hud-btn:hover { opacity: 1; background: var(--hover); }
.hud-btn.active { opacity: 1; background: var(--brand-soft); color: var(--brand-text); }
.hud-zoom { font: 11.5px/1 var(--mono); min-width: 44px; text-align: center; }
.hud-sep { width: 1px; height: 14px; background: var(--line-strong); margin: 0 3px; }
.hud-select {
  border: 0;
  background: transparent;
  font: 11.5px/1 var(--mono);
  color: inherit;
  cursor: pointer;
  padding: 2px 4px;
  outline: none;
}
.hud-select option { background: var(--panel); color: var(--text); }

.filmstrip {
  border-top: 1px solid var(--line);
  background: var(--panel);
  padding: 8px 12px 10px;
  user-select: none;
}
.film-head {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 11.5px;
  font-weight: 600;
  color: var(--muted);
  margin-bottom: 7px;
}
.film-cnt { font-family: var(--mono); color: var(--subtle); font-weight: 400; }
.film-scroll { display: flex; gap: 10px; overflow-x: auto; padding-bottom: 2px; }
.film-card {
  width: 142px;
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  gap: 5px;
  text-align: left;
}
.film-thumb {
  width: 142px;
  height: 80px;
  border-radius: 6px;
  overflow: hidden;
  border: 1.5px solid var(--line);
  background: var(--bg);
  display: flex;
  align-items: center;
  justify-content: center;
  transition: border-color 0.14s var(--ease), box-shadow 0.14s var(--ease);
}
.film-card.active .film-thumb {
  border-color: var(--brand);
  box-shadow: 0 0 0 2px var(--brand-soft);
}
.film-thumb img { width: 100%; height: 100%; object-fit: cover; display: block; }
.film-ph { font-family: var(--mono); font-size: 13px; color: var(--subtle); }
.film-foot { display: flex; align-items: center; gap: 5px; font-size: 11px; }
.film-num { font-family: var(--mono); color: var(--subtle); }
.film-name { flex: 1; color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.film-tr {
  font: 9.5px/1.2 var(--mono);
  padding: 1px 4px;
  border-radius: 4px;
  background: var(--float);
  border: 1px solid var(--line);
  color: var(--brand-text);
  max-width: 64px;
  overflow: hidden;
  text-overflow: ellipsis;
}

.timeline {
  border-top: 1px solid var(--line);
  background: var(--panel);
  padding: 8px 12px;
  user-select: none;
}
.tl-controls { display: flex; align-items: center; gap: 8px; }
.tl-clock { font: 11.5px/1 var(--mono); color: var(--text); white-space: nowrap; }
.tl-dur { color: var(--subtle); }
.tl-slider { flex: 1; accent-color: var(--brand); cursor: pointer; }
.speed-group {
  display: inline-flex;
  padding: 2px;
  border-radius: 6px;
  background: var(--bg);
  border: 1px solid var(--line);
}
.spd-btn {
  padding: 2px 6px;
  border-radius: 4px;
  font: 11px/1.2 var(--mono);
  color: var(--subtle);
}
.spd-btn.active { background: var(--brand-soft); color: var(--brand-text); font-weight: 600; }
</style>
