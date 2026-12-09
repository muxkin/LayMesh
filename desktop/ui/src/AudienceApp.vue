<script setup>
import { ref, computed, watch, nextTick, onMounted, onBeforeUnmount } from 'vue';
import AppIcon from './components/AppIcon.vue';
import { invoke, listen, emit, getCurrentWindow, unpackBinaryFrame, fetchPageThumbnailUrl } from './lib/ipc.js';
import { loadWebGLCompositor, loadDirectTransitions } from './lib/runtime-staged.js';

const canvasRef = ref(null);
const stageBoxRef = ref(null);
const gridSearchRef = ref(null);

const summary = ref(null);
const presState = ref({
  active: true,
  pageIndex: 0,
  pageCount: 1,
  direction: 1,
  timeSec: 0,
  playing: false,
  blackout: null,
  laser: null,
  inkStrokes: [],
  fullscreen: true,
});

const hudInfo = ref('Audience 4K');
const barVisible = ref(false);
const gridOpen = ref(false);
const gridQuery = ref('');
const thumbs = ref({});
const ctxMenu = ref(null); // { x, y }

let compositor = null;
let transitions = null;
let currentPage = -1;
let currentTimeSec = 0;
let currentRevision = -1;
let renderSerial = 0;
let wheelLockUntil = 0;
let barHideTimer = 0;
let unlistenFns = [];

const pages = computed(() => summary.value?.pages || []);
const curPageMeta = computed(() => pages.value[presState.value.pageIndex] || null);
const currentInkStrokes = computed(() =>
  (presState.value.inkStrokes || []).filter((s) => s.pageIndex === presState.value.pageIndex)
);

const filteredGridPages = computed(() => {
  const q = gridQuery.value.trim().toLowerCase();
  if (!q) return pages.value;
  return pages.value.filter(
    (p) =>
      p.name.toLowerCase().includes(q) ||
      String(p.index + 1).includes(q) ||
      (p.pageTransition?.name || '').toLowerCase().includes(q)
  );
});

const stageAspectStyle = computed(() => {
  const w = curPageMeta.value?.width || 320;
  const h = curPageMeta.value?.height || 180;
  return { aspectRatio: `${w} / ${h}` };
});

function strokeToPath(points) {
  if (!points || points.length < 2) return '';
  return points.map(([x, y], i) => `${i === 0 ? 'M' : 'L'}${(x * 1000).toFixed(1)},${(y * 1000).toFixed(1)}`).join(' ');
}

function sendCmd(action, extra = {}) {
  return invoke('presentation_command', { cmd: { action, ...extra } }).catch(() => {});
}

async function toggleFullscreen() {
  try {
    const win = getCurrentWindow();
    const isFs = await win.isFullscreen();
    await win.setFullscreen(!isFs);
  } catch {}
}

function showFloatingBar() {
  barVisible.value = true;
  if (barHideTimer) clearTimeout(barHideTimer);
  barHideTimer = setTimeout(() => {
    if (!gridOpen.value && !ctxMenu.value) barVisible.value = false;
  }, 2400);
}

async function openGrid() {
  gridOpen.value = true;
  gridQuery.value = '';
  ctxMenu.value = null;
  await nextTick();
  refreshGridThumbs();
}

async function refreshGridThumbs() {
  if (!summary.value?.pages?.length) return;
  const rev = summary.value.revision;
  for (const p of summary.value.pages) {
    if (thumbs.value[p.index]) continue;
    try {
      const url = await fetchPageThumbnailUrl(rev, p.index, 420);
      thumbs.value = { ...thumbs.value, [p.index]: url };
    } catch {}
  }
}

function jumpFromGrid(idx) {
  gridOpen.value = false;
  sendCmd('go', { pageIndex: idx });
}

async function loadPageResource(resId, pageIndex = presState.value.pageIndex) {
  try {
    const buf = await invoke('get_page_resource', {
      pageIndex,
      resourceId: resId,
    });
    return { bytes: new Uint8Array(buf), mime: 'image/png' };
  } catch {
    return null;
  }
}

async function renderPage(pageIndex, timeSec, opts = {}) {
  if (!compositor || !summary.value?.pages?.length) return;
  const page = summary.value.pages[pageIndex];
  if (!page) return;

  const mySerial = ++renderSerial;
  const prevPage = currentPage;
  const canTransition =
    Boolean(opts.animateTransition) &&
    transitions &&
    prevPage >= 0 &&
    prevPage !== pageIndex &&
    !presState.value.blackout;

  let spec = null;
  let reverse = false;
  let trPageIndex = pageIndex;
  if (canTransition) {
    reverse = pageIndex < prevPage;
    trPageIndex = reverse ? prevPage : pageIndex;
    const trPage = summary.value.pages[trPageIndex];
    if (trPage?.pageTransition?.name && trPage.pageTransition.name !== 'none') {
      spec = trPage.pageTransition;
    }
  }

  // Always cancel any running transition immediately on new keypress
  transitions?.cancel();
  if (spec) {
    transitions.captureFrom();
  }

  const dpr = Math.min(2, window.devicePixelRatio || 1);
  const wPx = Math.min(3840, Math.max(640, Math.round(window.innerWidth * dpr)));
  const hPx = Math.max(64, Math.round(wPx / (page.width / Math.max(1, page.height))));
  const switchedPage = prevPage !== pageIndex || (summary.value?.revision ?? -1) !== currentRevision;

  const t0 = performance.now();
  const buf = await invoke('render_frame_packed', {
    label: 'audience',
    pageIndex,
    width: wPx,
    height: hPx,
    timeSec,
    resetTextures: switchedPage,
  });
  if (mySerial !== renderSerial) return;

  const frame = unpackBinaryFrame(buf);
  compositor.renderPlan(frame.plan, {
    gpu_upload_bytes: (i) => frame.byteArrays[i],
    clear_gpu_uploads: () => {},
  });
  compositor.gl.flush();

  currentPage = pageIndex;
  currentTimeSec = timeSec;
  currentRevision = summary.value.revision;
  const elapsed = (performance.now() - t0).toFixed(1);
  hudInfo.value = `Audience ${wPx >= 3200 ? '4K' : wPx + 'p'} · P${pageIndex + 1}/${pages.value.length} · ${elapsed} ms`;

  if (spec && transitions) {
    const res = await transitions.play(spec, reverse, (resId) => loadPageResource(resId, trPageIndex));
    if (mySerial !== renderSerial) return;
    if (res) {
      await emit('laymesh:audience-transition', {
        fromPage: prevPage,
        toPage: pageIndex,
        ...res,
      });
    }
  }
}

function applyPresentationState(st) {
  if (!st) return;
  const pageChanged = st.pageIndex !== currentPage;
  const timeChanged = Math.abs((st.timeSec || 0) - currentTimeSec) > 0.001;
  const revChanged = (summary.value?.revision ?? -1) !== currentRevision;
  presState.value = st;

  if (!st.active) return;

  // Fast-path: laser / ink / blackout only updates skip WebGL2 re-render completely
  if (!pageChanged && !timeChanged && !revChanged) return;
  renderPage(st.pageIndex, st.timeSec || 0, { animateTransition: pageChanged });
}

function onStageClick(e) {
  if (ctxMenu.value) {
    ctxMenu.value = null;
    return;
  }
  if (gridOpen.value) return;
  if (e.button === 0) {
    sendCmd('next');
  }
}

function onContextMenu(e) {
  e.preventDefault();
  ctxMenu.value = {
    x: Math.min(e.clientX, window.innerWidth - 200),
    y: Math.min(e.clientY, window.innerHeight - 230),
  };
}

function onWheel(e) {
  if (gridOpen.value) return;
  const now = performance.now();
  if (now < wheelLockUntil) return;
  if (Math.abs(e.deltaY) < 12) return;
  wheelLockUntil = now + 220;
  sendCmd(e.deltaY > 0 ? 'next' : 'prev');
}

function onKeydown(e) {
  const inSearch = e.target === gridSearchRef.value;

  if (gridOpen.value) {
    if (e.key === 'Escape' || (!inSearch && (e.key === 'g' || e.key === 'G'))) {
      e.preventDefault();
      gridOpen.value = false;
      return;
    }
    if (!inSearch && /^[1-9]$/.test(e.key)) {
      const idx = Number(e.key) - 1;
      if (idx < pages.value.length) {
        e.preventDefault();
        jumpFromGrid(idx);
      }
      return;
    }
    return;
  }

  switch (e.key) {
    case 'ArrowRight':
    case 'ArrowDown':
    case 'PageDown':
    case ' ':
    case 'Enter':
      e.preventDefault();
      sendCmd('next');
      break;
    case 'ArrowLeft':
    case 'ArrowUp':
    case 'PageUp':
    case 'Backspace':
      e.preventDefault();
      sendCmd('prev');
      break;
    case 'Home':
      e.preventDefault();
      sendCmd('go', { pageIndex: 0 });
      break;
    case 'End':
      e.preventDefault();
      sendCmd('go', { pageIndex: Math.max(0, pages.value.length - 1) });
      break;
    case 'g':
    case 'G':
      e.preventDefault();
      openGrid();
      break;
    case 'b':
    case 'B':
      e.preventDefault();
      sendCmd('black');
      break;
    case 'w':
    case 'W':
      e.preventDefault();
      sendCmd('white');
      break;
    case 's':
    case 'S':
      e.preventDefault();
      sendCmd('toggle-play');
      break;
    case 'r':
    case 'R':
      e.preventDefault();
      sendCmd('replay');
      break;
    case 'F11':
      e.preventDefault();
      toggleFullscreen();
      break;
    case 'Escape':
      e.preventDefault();
      sendCmd('end');
      break;
  }
}

watch(
  () => summary.value?.revision,
  () => {
    thumbs.value = {};
    if (gridOpen.value) refreshGridThumbs();
  }
);

onMounted(async () => {
  window.addEventListener('keydown', onKeydown, true);
  window.addEventListener('wheel', onWheel, { passive: true });
  window.addEventListener('resize', () => {
    if (currentPage >= 0) renderPage(currentPage, currentTimeSec, { animateTransition: false });
  });

  const [WebGL2LayerCompositor, DirectWebGL2Transitions] = await Promise.all([
    loadWebGLCompositor(),
    loadDirectTransitions(),
  ]);
  compositor =
    WebGL2LayerCompositor.create(canvasRef.value, { preserveDrawingBuffer: false, allowSoftwareGL: false }) ||
    WebGL2LayerCompositor.create(canvasRef.value, { preserveDrawingBuffer: false, allowSoftwareGL: true });
  if (compositor) {
    transitions = new DirectWebGL2Transitions(compositor);
  }

  const [ws, st] = await Promise.all([
    invoke('get_workspace_info'),
    invoke('get_presentation_state'),
  ]);
  summary.value = ws.summary;
  presState.value = st;

  await renderPage(st.pageIndex || 0, st.timeSec || 0, { animateTransition: false });
  if (ws.initialView === 'audience-grid') {
    await openGrid();
  }
  await emit('laymesh:audience-ready', {
    pageIndex: st.pageIndex || 0,
    pageCount: ws.summary?.pages?.length || 0,
    backend: compositor?.backend || 'none',
  });

  unlistenFns.push(
    await listen('presentation:state', ({ payload }) => applyPresentationState(payload))
  );
  unlistenFns.push(
    await listen('presentation:sync', ({ payload }) => {
      if (!payload) return;
      renderPage(payload.pageIndex, payload.timeSec, { animateTransition: false });
    })
  );
  unlistenFns.push(
    await listen('compile:updated', ({ payload }) => {
      summary.value = payload;
      renderPage(presState.value.pageIndex || 0, currentTimeSec, { animateTransition: false });
    })
  );
});

onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKeydown, true);
  window.removeEventListener('wheel', onWheel);
  if (barHideTimer) clearTimeout(barHideTimer);
  transitions?.cancel();
  compositor?.dispose?.();
  compositor = null;
  for (const fn of unlistenFns) fn?.();
});
</script>

<template>
  <div
    class="audience-root"
    @mousemove="showFloatingBar"
    @click="onStageClick"
    @contextmenu="onContextMenu"
  >
    <!-- Live 4K Slide Stage -->
    <div ref="stageBoxRef" class="stage-box" :style="stageAspectStyle">
      <canvas ref="canvasRef" class="stage-canvas" />

      <!-- Synced Highlighter Ink Overlay -->
      <svg class="ink-layer" viewBox="0 0 1000 1000" preserveAspectRatio="none">
        <path
          v-for="(stroke, idx) in currentInkStrokes"
          :key="idx"
          :d="strokeToPath(stroke.points)"
          :stroke="stroke.color"
          :stroke-width="stroke.width"
          fill="none"
          stroke-linecap="round"
          stroke-linejoin="round"
          opacity="0.85"
        />
      </svg>

      <!-- Synced Glowing Laser Dot -->
      <div
        v-if="presState.laser && !presState.blackout"
        class="laser-dot"
        :style="{ left: presState.laser[0] * 100 + '%', top: presState.laser[1] * 100 + '%' }"
      />
    </div>

    <!-- Blackout / Whiteout Masks -->
    <div v-if="presState.blackout === 'black'" class="mask black" />
    <div v-if="presState.blackout === 'white'" class="mask white" />

    <!-- Subtle Top-Right Telemetry Badge (only when HUD bar visible) -->
    <div class="hud-chip" :class="{ visible: barVisible }">{{ hudInfo }}</div>

    <!-- Auto-Fade Frosted Bottom Stage Control Pill -->
    <div class="stage-pill" :class="{ visible: barVisible }" @click.stop>
      <button class="pill-btn" :disabled="presState.pageIndex <= 0" @click="sendCmd('prev')" title="上一页">
        <AppIcon name="chevron-left" :size="15" />
      </button>
      <span class="pill-page">{{ presState.pageIndex + 1 }} / {{ Math.max(1, pages.length) }}</span>
      <button class="pill-btn" :disabled="presState.pageIndex >= pages.length - 1" @click="sendCmd('next')" title="下一页">
        <AppIcon name="chevron-right" :size="15" />
      </button>
      <span class="pill-sep" />
      <button class="pill-btn" @click="openGrid" title="全页网格概览 (G)">
        <AppIcon name="grid" :size="14" /><span>网格 G</span>
      </button>
      <button class="pill-btn" :class="{ active: presState.blackout === 'black' }" @click="sendCmd('black')" title="黑屏 (B)">
        黑屏
      </button>
      <button class="pill-btn" @click="toggleFullscreen" title="切换全屏 (F11)">
        <AppIcon name="fullscreen" :size="14" />
      </button>
      <button class="pill-btn danger" @click="sendCmd('end')" title="退出放映 (Esc)">
        <AppIcon name="close" :size="14" />
      </button>
    </div>

    <!-- G-Key Frosted 3x2 Slide Grid Overview -->
    <div v-if="gridOpen" class="grid-overlay" @click.stop @pointerdown.self="gridOpen = false">
      <div class="grid-panel">
        <header class="grid-head">
          <div class="grid-title">
            <AppIcon name="grid" :size="16" class="brand-ic" />
            <strong>幻灯片全览</strong>
            <span class="grid-count">{{ pages.length }} 页</span>
          </div>
          <div class="grid-search">
            <AppIcon name="search" :size="14" />
            <input ref="gridSearchRef" v-model="gridQuery" placeholder="按标题、页码或转场筛选..." />
          </div>
          <div class="grid-hint">
            <span>按 <kbd>1</kbd>–<kbd>9</kbd> 快速跳转</span>
            <button class="pill-btn" @click="gridOpen = false"><AppIcon name="close" :size="14" /></button>
          </div>
        </header>

        <div class="grid-cards">
          <button
            v-for="p in filteredGridPages"
            :key="p.index"
            class="grid-card"
            :class="{ active: p.index === presState.pageIndex }"
            @click="jumpFromGrid(p.index)"
          >
            <div class="gc-thumb">
              <img v-if="thumbs[p.index]" :src="thumbs[p.index]" :alt="p.name" />
              <div v-else class="gc-loading">P{{ p.index + 1 }}</div>
              <span class="gc-num">{{ p.index + 1 }}</span>
              <span v-if="p.pageTransition?.name && p.pageTransition.name !== 'none'" class="gc-tr">
                {{ p.pageTransition.name }}
              </span>
            </div>
            <div class="gc-meta">
              <span class="gc-name">{{ p.name }}</span>
              <span class="gc-dim">{{ p.width.toFixed(0) }}×{{ p.height.toFixed(0) }} mm</span>
            </div>
          </button>
        </div>
      </div>
    </div>

    <!-- Custom Dark Presentation Context Menu -->
    <div
      v-if="ctxMenu"
      class="aud-ctx"
      :style="{ left: ctxMenu.x + 'px', top: ctxMenu.y + 'px' }"
      @click.stop
    >
      <button class="ctx-item" @click="ctxMenu = null; sendCmd('prev')">上一页 <span class="ctx-k">←</span></button>
      <button class="ctx-item" @click="ctxMenu = null; sendCmd('next')">下一页 <span class="ctx-k">→</span></button>
      <div class="ctx-sep" />
      <button class="ctx-item" @click="openGrid()">全页网格概览 <span class="ctx-k">G</span></button>
      <button class="ctx-item" @click="ctxMenu = null; sendCmd('black')">黑屏暂停 <span class="ctx-k">B</span></button>
      <button class="ctx-item" @click="ctxMenu = null; sendCmd('white')">白屏暂停 <span class="ctx-k">W</span></button>
      <div class="ctx-sep" />
      <button class="ctx-item danger" @click="ctxMenu = null; sendCmd('end')">退出放映 <span class="ctx-k">Esc</span></button>
    </div>
  </div>
</template>

<style scoped>
.audience-root {
  position: fixed;
  inset: 0;
  background: #000;
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  user-select: none;
}

.stage-box {
  position: relative;
  max-width: 100vw;
  max-height: 100vh;
  width: 100%;
  height: auto;
  display: flex;
  align-items: center;
  justify-content: center;
}

.stage-canvas {
  width: 100%;
  height: 100%;
  max-width: 100vw;
  max-height: 100vh;
  object-fit: contain;
  display: block;
}

.ink-layer {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  pointer-events: none;
}

.laser-dot {
  position: absolute;
  width: 24px;
  height: 24px;
  margin: -12px 0 0 -12px;
  border-radius: 50%;
  background: radial-gradient(circle, #fff 0%, #ff3b30 42%, rgba(255, 59, 48, 0) 76%);
  box-shadow: 0 0 28px 10px rgba(255, 59, 48, 0.72);
  pointer-events: none;
  z-index: 20;
}

.mask { position: fixed; inset: 0; z-index: 30; }
.mask.black { background: #000; }
.mask.white { background: #fff; }

.hud-chip {
  position: fixed;
  top: 14px;
  right: 16px;
  z-index: 50;
  padding: 5px 10px;
  border-radius: 999px;
  background: rgba(14, 18, 24, 0.72);
  backdrop-filter: blur(12px);
  border: 1px solid rgba(255, 255, 255, 0.12);
  color: #cbd5e1;
  font: 11px var(--mono);
  opacity: 0;
  transition: opacity 200ms;
  pointer-events: none;
}
.hud-chip.visible { opacity: 1; }

.stage-pill {
  position: fixed;
  bottom: 22px;
  left: 50%;
  transform: translateX(-50%) translateY(8px);
  z-index: 60;
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 6px 10px;
  border-radius: 999px;
  background: rgba(16, 20, 27, 0.82);
  backdrop-filter: blur(18px);
  border: 1px solid rgba(255, 255, 255, 0.14);
  box-shadow: 0 14px 36px rgba(0, 0, 0, 0.55);
  opacity: 0;
  pointer-events: none;
  transition: opacity 200ms, transform 200ms;
}
.stage-pill.visible {
  opacity: 1;
  pointer-events: auto;
  transform: translateX(-50%) translateY(0);
}
.pill-page { font-family: var(--mono); font-size: 12px; color: #f1f5f9; padding: 0 6px; }
.pill-sep { width: 1px; height: 16px; background: rgba(255, 255, 255, 0.14); margin: 0 2px; }
.pill-btn {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  height: 28px;
  padding: 0 9px;
  border-radius: 999px;
  color: #dbe3eb;
  font-size: 12px;
  transition: background 120ms, color 120ms;
}
.pill-btn:hover:not(:disabled) { background: rgba(255, 255, 255, 0.12); color: #fff; }
.pill-btn:disabled { opacity: 0.35; cursor: not-allowed; }
.pill-btn.active { background: rgba(16, 164, 127, 0.3); color: #52e5bc; }
.pill-btn.danger:hover { background: rgba(239, 68, 68, 0.3); color: #fecaca; }

.grid-overlay {
  position: fixed;
  inset: 0;
  z-index: 90;
  background: rgba(8, 11, 16, 0.84);
  backdrop-filter: blur(20px);
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 28px;
}

.grid-panel {
  width: min(1160px, 100%);
  max-height: 100%;
  background: rgba(20, 24, 31, 0.94);
  border: 1px solid rgba(255, 255, 255, 0.12);
  border-radius: 16px;
  box-shadow: 0 24px 72px rgba(0, 0, 0, 0.72);
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.grid-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 14px 18px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.grid-title { display: flex; align-items: center; gap: 8px; color: #f8fafc; font-size: 14px; }
.brand-ic { color: #10a47f; }
.grid-count { font: 11.5px var(--mono); color: #94a3b8; padding: 2px 8px; border-radius: 999px; background: rgba(255,255,255,0.06); }

.grid-search {
  flex: 1;
  max-width: 340px;
  display: flex;
  align-items: center;
  gap: 8px;
  background: rgba(255, 255, 255, 0.06);
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 8px;
  padding: 0 10px;
  height: 32px;
  color: #94a3b8;
}
.grid-search input {
  flex: 1;
  background: transparent;
  border: none;
  outline: none;
  color: #f8fafc;
  font-size: 12.5px;
}

.grid-hint { display: flex; align-items: center; gap: 10px; font-size: 12px; color: #94a3b8; }
.grid-hint kbd {
  padding: 1px 5px;
  border-radius: 4px;
  background: rgba(255,255,255,0.1);
  font: 11px var(--mono);
  color: #e2e8f0;
}

.grid-cards {
  padding: 18px;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
  gap: 16px;
  overflow-y: auto;
}

.grid-card {
  background: #11151b;
  border: 2px solid rgba(255, 255, 255, 0.08);
  border-radius: 12px;
  overflow: hidden;
  text-align: left;
  transition: transform 130ms, border-color 130ms, box-shadow 130ms;
}
.grid-card:hover { transform: translateY(-2px); border-color: rgba(255, 255, 255, 0.24); }
.grid-card.active {
  border-color: #10a47f;
  box-shadow: 0 0 0 3px rgba(16, 164, 127, 0.25);
}

.gc-thumb { position: relative; aspect-ratio: 16 / 9; background: #07090c; overflow: hidden; }
.gc-thumb img { width: 100%; height: 100%; object-fit: cover; display: block; }
.gc-loading { width: 100%; height: 100%; display: flex; align-items: center; justify-content: center; color: #64748b; font: 14px var(--mono); }
.gc-num {
  position: absolute;
  left: 8px;
  top: 8px;
  padding: 2px 7px;
  border-radius: 5px;
  background: rgba(0, 0, 0, 0.75);
  color: #fff;
  font: 11px var(--mono);
}
.gc-tr {
  position: absolute;
  right: 8px;
  bottom: 8px;
  padding: 2px 7px;
  border-radius: 5px;
  background: rgba(16, 164, 127, 0.88);
  color: #fff;
  font: 10.5px var(--mono);
}
.gc-meta {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 9px 11px;
}
.gc-name { font-size: 12.5px; font-weight: 500; color: #e2e8f0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.gc-dim { font: 11px var(--mono); color: #7c8996; flex-shrink: 0; }

.aud-ctx {
  position: fixed;
  z-index: 120;
  width: 192px;
  padding: 5px;
  border-radius: 10px;
  background: rgba(20, 24, 31, 0.96);
  backdrop-filter: blur(14px);
  border: 1px solid rgba(255, 255, 255, 0.14);
  box-shadow: 0 16px 40px rgba(0, 0, 0, 0.65);
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.ctx-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 7px 10px;
  border-radius: 6px;
  color: #e2e8f0;
  font-size: 12.5px;
}
.ctx-item:hover { background: rgba(255, 255, 255, 0.1); }
.ctx-item.danger { color: #fca5a5; }
.ctx-item.danger:hover { background: rgba(239, 68, 68, 0.2); }
.ctx-k { font: 11px var(--mono); color: #8c98a6; }
.ctx-sep { height: 1px; background: rgba(255, 255, 255, 0.08); margin: 3px 4px; }
</style>
