<script setup>
import { ref, computed, watch, onMounted, onBeforeUnmount } from 'vue';
import AppIcon from './AppIcon.vue';
import { invoke, unpackBinaryFrame, fetchPageThumbnailUrl, getCurrentWindow } from '../lib/ipc.js';
import { loadWebGLCompositor } from '../lib/runtime-staged.js';

const props = defineProps({
  summary: { type: Object, default: null },
  presState: { type: Object, required: true },
  monitors: { type: Array, default: () => [] },
  mediaCaps: { type: Object, default: null },
});

const emit = defineEmits(['end', 'toast']);

const curCanvasRef = ref(null);
const nextCanvasRef = ref(null);
const stageBoxRef = ref(null);

const toolMode = ref('laser'); // 'laser' | 'ink'
const inkColor = ref('#fbbf24');
const drawingPoints = ref([]);
const isDrawing = ref(false);
const localLaser = ref(null);
const noteFontSize = ref(15);
const elapsedSec = ref(0);
const wallClock = ref('');
const thumbs = ref({});

let curComp = null;
let nextComp = null;
let timerInterval = 0;
let animRaf = 0;
let lastAnimTs = 0;
let localAnimTime = 0;
let curBusy = false;
let curPending = null;
let lastLaserSent = 0;

const pages = computed(() => props.summary?.pages || []);
const curIndex = computed(() => props.presState?.pageIndex || 0);
const curPage = computed(() => pages.value[curIndex.value] || null);
const nextPage = computed(() => pages.value[curIndex.value + 1] || null);
const targetMinutes = computed(() => props.presState?.targetMinutes || 15);
const targetSec = computed(() => targetMinutes.value * 60);
const progressPct = computed(() => Math.min(100, (elapsedSec.value / Math.max(60, targetSec.value)) * 100));
const timerStatus = computed(() => {
  if (elapsedSec.value >= targetSec.value) return 'overtime';
  if (elapsedSec.value >= targetSec.value * 0.8) return 'warn';
  return 'normal';
});

const currentInkStrokes = computed(() =>
  (props.presState?.inkStrokes || []).filter((s) => s.pageIndex === curIndex.value)
);

const nextTransitionLabel = computed(() => {
  const tr = nextPage.value?.pageTransition;
  if (!tr || !tr.name || tr.name === 'none') return '无转场';
  return `${tr.name} · ${tr.durationMs || 600}ms`;
});

const noteLines = computed(() => {
  const raw = curPage.value?.speakerNotes?.trim();
  if (!raw) return [];
  return raw.split(/\r?\n/).map((l) => l.trim()).filter(Boolean);
});

const stageAspectStyle = computed(() => {
  const w = curPage.value?.width || 320;
  const h = curPage.value?.height || 180;
  return { aspectRatio: `${w} / ${h}` };
});

const nextAspectStyle = computed(() => {
  const w = nextPage.value?.width || curPage.value?.width || 320;
  const h = nextPage.value?.height || curPage.value?.height || 180;
  return { aspectRatio: `${w} / ${h}` };
});

function fmtMmSs(totalSec) {
  const s = Math.max(0, Math.floor(totalSec));
  const mm = String(Math.floor(s / 60)).padStart(2, '0');
  const ss = String(s % 60).padStart(2, '0');
  return `${mm}:${ss}`;
}

function strokeToPath(points) {
  if (!points || points.length < 2) return '';
  return points.map(([x, y], i) => `${i === 0 ? 'M' : 'L'}${(x * 1000).toFixed(1)},${(y * 1000).toFixed(1)}`).join(' ');
}

function sendCmd(action, extra = {}) {
  return invoke('presentation_command', { cmd: { action, ...extra } }).catch((err) => {
    emit('toast', { kind: 'error', title: '演讲控制失败', detail: String(err) });
  });
}

function onMonitorChange(e) {
  e.target.blur();
  sendCmd('switch-monitor', { monitorIndex: Number(e.target.value), fullscreen: true });
}

function identifyMonitors() {
  invoke('identify_monitors').catch(() => {});
}

function adjustTargetMinutes(delta) {
  const next = Math.max(1, Math.min(180, targetMinutes.value + delta));
  sendCmd('set-target-minutes', { targetMinutes: next });
}

function resetTimer() {
  elapsedSec.value = 0;
}

async function togglePresenterFullscreen() {
  try {
    const win = getCurrentWindow();
    const isFs = await win.isFullscreen();
    await win.setFullscreen(!isFs);
  } catch {}
}

let lastPageForSlot = { 'presenter-current': -1, 'presenter-next': -1 };

async function renderSlot(comp, windowLabel, pageIndex, timeSec, maxWidth) {
  if (!comp || !pages.value[pageIndex]) return;
  const page = pages.value[pageIndex];
  const dpr = Math.min(2, window.devicePixelRatio || 1);
  const wPx = Math.max(240, Math.min(maxWidth, Math.round(maxWidth * dpr)));
  const aspect = page.width / Math.max(1, page.height);
  const hPx = Math.max(64, Math.round(wPx / aspect));
  const switched = lastPageForSlot[windowLabel] !== pageIndex;
  const buf = await invoke('render_frame_packed', {
    label: windowLabel,
    pageIndex,
    width: wPx,
    height: hPx,
    timeSec,
    resetTextures: switched,
  });
  const frame = unpackBinaryFrame(buf);
  comp.renderPlan(frame.plan, {
    gpu_upload_bytes: (i) => frame.byteArrays[i],
    clear_gpu_uploads: () => {},
  });
  comp.gl.flush();
  lastPageForSlot[windowLabel] = pageIndex;
}

async function renderCurrent(pageIndex = curIndex.value, timeSec = props.presState?.timeSec || 0) {
  if (!curComp) return;
  if (curBusy) {
    curPending = { pageIndex, timeSec };
    return;
  }
  curBusy = true;
  try {
    await renderSlot(curComp, 'presenter-current', pageIndex, timeSec, 1280);
  } finally {
    curBusy = false;
    if (curPending) {
      const p = curPending;
      curPending = null;
      renderCurrent(p.pageIndex, p.timeSec);
    }
  }
}

async function renderNext(pageIndex = curIndex.value + 1) {
  if (!nextComp || !pages.value[pageIndex]) return;
  await renderSlot(nextComp, 'presenter-next', pageIndex, 0, 560);
}

async function refreshThumbnails() {
  if (!props.summary?.pages?.length) return;
  const rev = props.summary.revision;
  for (const p of props.summary.pages) {
    try {
      const url = await fetchPageThumbnailUrl(rev, p.index, 240);
      thumbs.value = { ...thumbs.value, [p.index]: url };
    } catch {}
  }
}

function normPointer(e) {
  const rect = stageBoxRef.value?.getBoundingClientRect();
  if (!rect || !rect.width || !rect.height) return null;
  const x = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
  const y = Math.max(0, Math.min(1, (e.clientY - rect.top) / rect.height));
  return [x, y];
}

function onStagePointerDown(e) {
  if (e.button !== 0) return;
  const pt = normPointer(e);
  if (!pt) return;
  if (toolMode.value === 'ink') {
    isDrawing.value = true;
    drawingPoints.value = [pt];
    e.currentTarget.setPointerCapture?.(e.pointerId);
  } else {
    localLaser.value = pt;
    sendCmd('laser', { laser: pt });
  }
}

function onStagePointerMove(e) {
  const pt = normPointer(e);
  if (!pt) return;
  if (toolMode.value === 'ink') {
    if (!isDrawing.value) return;
    const prev = drawingPoints.value[drawingPoints.value.length - 1];
    if (!prev || Math.hypot(pt[0] - prev[0], pt[1] - prev[1]) > 0.004) {
      drawingPoints.value = [...drawingPoints.value, pt];
    }
  } else if (e.buttons & 1) {
    localLaser.value = pt;
    const now = performance.now();
    if (now - lastLaserSent > 24) {
      lastLaserSent = now;
      sendCmd('laser', { laser: pt });
    }
  }
}

function onStagePointerUp() {
  if (toolMode.value === 'ink' && isDrawing.value) {
    isDrawing.value = false;
    if (drawingPoints.value.length >= 2) {
      sendCmd('ink-add', {
        stroke: {
          pageIndex: curIndex.value,
          color: inkColor.value,
          width: 4.2,
          points: drawingPoints.value,
        },
      });
    }
    drawingPoints.value = [];
  } else if (toolMode.value === 'laser' && localLaser.value) {
    localLaser.value = null;
    sendCmd('laser-off');
  }
}

function onStagePointerLeave() {
  if (toolMode.value === 'laser' && localLaser.value) {
    localLaser.value = null;
    sendCmd('laser-off');
  }
}

function onKeydown(e) {
  const tag = e.target?.tagName;
  if (tag === 'INPUT' || tag === 'TEXTAREA') return;
  if (tag === 'SELECT' || tag === 'BUTTON') {
    e.target.blur();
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
    case 'c':
    case 'C':
      e.preventDefault();
      sendCmd('ink-clear');
      break;
    case 'F11':
      e.preventDefault();
      togglePresenterFullscreen();
      break;
    case 'Escape':
      e.preventDefault();
      sendCmd('end');
      emit('end');
      break;
  }
}

function animTick(now) {
  if (!props.presState?.playing) {
    animRaf = 0;
    return;
  }
  const dur = curPage.value?.duration || 0;
  if (dur <= 0) {
    animRaf = 0;
    return;
  }
  const dt = Math.min(0.1, (now - lastAnimTs) / 1000);
  lastAnimTs = now;
  localAnimTime = (localAnimTime + dt) % dur;
  invoke('sync_presentation', {
    payload: {
      pageIndex: curIndex.value,
      timeSec: localAnimTime,
      playing: true,
      blackout: props.presState.blackout || null,
    },
  }).catch(() => {});
  renderCurrent(curIndex.value, localAnimTime);
  animRaf = requestAnimationFrame(animTick);
}

watch(
  () => [props.summary?.revision, props.presState?.pageIndex, props.presState?.timeSec],
  ([, idx, t]) => {
    localAnimTime = t || 0;
    renderCurrent(idx || 0, localAnimTime);
    renderNext((idx || 0) + 1);
  }
);

watch(
  () => props.summary?.revision,
  () => refreshThumbnails()
);

watch(
  () => props.presState?.playing,
  (isPlaying) => {
    if (isPlaying && !animRaf) {
      lastAnimTs = performance.now();
      animRaf = requestAnimationFrame(animTick);
    } else if (!isPlaying && animRaf) {
      cancelAnimationFrame(animRaf);
      animRaf = 0;
    }
  }
);

onMounted(async () => {
  const updateClock = () => {
    const d = new Date();
    wallClock.value = d.toTimeString().slice(0, 8);
  };
  updateClock();
  timerInterval = setInterval(() => {
    updateClock();
    if (!props.presState?.timerPaused) elapsedSec.value += 1;
  }, 1000);

  window.addEventListener('keydown', onKeydown, true);

  const WebGL2LayerCompositor = await loadWebGLCompositor();
  curComp =
    WebGL2LayerCompositor.create(curCanvasRef.value, { preserveDrawingBuffer: false, allowSoftwareGL: false }) ||
    WebGL2LayerCompositor.create(curCanvasRef.value, { preserveDrawingBuffer: false, allowSoftwareGL: true });
  nextComp =
    WebGL2LayerCompositor.create(nextCanvasRef.value, { preserveDrawingBuffer: false, allowSoftwareGL: false }) ||
    WebGL2LayerCompositor.create(nextCanvasRef.value, { preserveDrawingBuffer: false, allowSoftwareGL: true });

  await renderCurrent(curIndex.value, props.presState?.timeSec || 0);
  await renderNext(curIndex.value + 1);
  refreshThumbnails();
});

onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKeydown, true);
  if (timerInterval) clearInterval(timerInterval);
  if (animRaf) cancelAnimationFrame(animRaf);
  curComp?.dispose?.();
  nextComp?.dispose?.();
  curComp = null;
  nextComp = null;
});
</script>

<template>
  <div class="presenter-root" @contextmenu.prevent>
    <!-- Presenter Top Header -->
    <header class="pr-header">
      <div class="pr-seg left">
        <AppIcon name="brand" :size="22" />
        <strong class="pr-title">{{ summary?.docName || 'LayMesh Presentation' }}</strong>
        <span class="pr-badge">演讲控制台</span>
      </div>

      <div class="pr-seg center">
        <div class="monitor-pill">
          <AppIcon name="monitor" :size="14" class="muted" />
          <select class="mon-select" :value="presState.monitorIndex" @change="onMonitorChange">
            <option v-for="m in monitors" :key="m.index" :value="m.index">
              屏幕 {{ m.index + 1 }} · {{ m.name }} ({{ m.width }}×{{ m.height }})
            </option>
          </select>
        </div>
        <button class="pr-btn" @click="identifyMonitors" title="在每块屏幕上闪现编号">
          <AppIcon name="identify" :size="14" /><span>识别屏幕</span>
        </button>
        <button
          class="pr-btn"
          :disabled="monitors.length < 2"
          @click="sendCmd('swap-screens')"
          title="将观众屏切换到下一台显示器"
        >
          <AppIcon name="swap" :size="14" /><span>交换屏幕</span>
        </button>
      </div>

      <div class="pr-seg right">
        <!-- Countdown Progress Timer -->
        <div class="timer-card" :class="timerStatus">
          <button class="t-ctl" @click="sendCmd('timer-toggle')" :title="presState.timerPaused ? '继续计时' : '暂停计时'">
            <AppIcon :name="presState.timerPaused ? 'play' : 'pause'" :size="12" />
          </button>
          <div class="t-mid">
            <div class="t-nums">
              <span class="t-elapsed">{{ fmtMmSs(elapsedSec) }}</span>
              <span class="t-sep">/</span>
              <span class="t-target">{{ targetMinutes }}:00</span>
            </div>
            <div class="t-bar"><span class="t-fill" :style="{ width: progressPct + '%' }" /></div>
          </div>
          <div class="t-step">
            <button class="t-mini" @click="adjustTargetMinutes(-5)" title="减少 5 分钟">−</button>
            <button class="t-mini" @click="adjustTargetMinutes(5)" title="增加 5 分钟">+</button>
            <button class="t-mini" @click="resetTimer" title="重置计时"><AppIcon name="replay" :size="11" /></button>
          </div>
        </div>

        <span class="wall-clock">{{ wallClock }}</span>

        <button class="pr-btn" @click="togglePresenterFullscreen" title="切换演讲者控制台全屏 (F11)">
          <AppIcon name="fullscreen" :size="14" />
        </button>

        <button class="pr-btn danger" @click="sendCmd('end'); emit('end')">
          <AppIcon name="close" :size="14" /><span>结束放映</span>
          <span class="kbd">Esc</span>
        </button>
      </div>
    </header>

    <!-- Main 2-Column Stage -->
    <div class="pr-body">
      <!-- Left: Current Live Slide + Laser/Ink Overlay + Controls -->
      <section class="pr-main">
        <div class="stage-meta">
          <span class="live-chip"><span class="live-dot" />观众屏同步输出中</span>
          <span class="slide-name">P{{ curIndex + 1 }} / {{ pages.length }} · {{ curPage?.name || 'Untitled' }}</span>
          <span v-if="presState.blackout" class="blackout-pill">
            {{ presState.blackout === 'black' ? '黑屏暂停中 (按 B 恢复)' : '白屏暂停中 (按 W 恢复)' }}
          </span>
        </div>

        <div class="stage-wrap">
          <div
            ref="stageBoxRef"
            class="stage-box"
            :class="{ 'ink-cursor': toolMode === 'ink', 'laser-cursor': toolMode === 'laser' }"
            :style="stageAspectStyle"
            @pointerdown="onStagePointerDown"
            @pointermove="onStagePointerMove"
            @pointerup="onStagePointerUp"
            @pointerleave="onStagePointerLeave"
          >
            <canvas ref="curCanvasRef" class="stage-canvas" />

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
                opacity="0.82"
              />
              <path
                v-if="drawingPoints.length > 1"
                :d="strokeToPath(drawingPoints)"
                :stroke="inkColor"
                stroke-width="4.2"
                fill="none"
                stroke-linecap="round"
                stroke-linejoin="round"
                opacity="0.82"
              />
            </svg>

            <!-- Laser Pointer Dot -->
            <div
              v-if="localLaser || presState.laser"
              class="laser-dot"
              :style="{
                left: ((localLaser || presState.laser)[0] * 100) + '%',
                top: ((localLaser || presState.laser)[1] * 100) + '%',
              }"
            />

            <!-- Blackout Visual Veil (dimmed on presenter so speaker still sees slide) -->
            <div v-if="presState.blackout" class="stage-veil" :class="presState.blackout">
              <span>{{ presState.blackout === 'black' ? '观众端已黑屏' : '观众端已白屏' }}</span>
            </div>
          </div>
        </div>

        <!-- Stage Control Dock -->
        <div class="pr-dock">
          <div class="dock-group">
            <button class="pr-btn" :disabled="curIndex <= 0" @click="sendCmd('prev')" title="上一页 (← / ↑)">
              <AppIcon name="chevron-left" :size="15" /><span>上一页</span>
            </button>
            <span class="page-counter">{{ curIndex + 1 }} / {{ Math.max(1, pages.length) }}</span>
            <button class="pr-btn primary" :disabled="curIndex >= pages.length - 1" @click="sendCmd('next')" title="下一页 (→ / ↓ / Space)">
              <span>下一页</span><AppIcon name="chevron-right" :size="15" />
            </button>
          </div>

          <div class="dock-group">
            <button
              class="pr-btn"
              :class="{ active: toolMode === 'laser' }"
              @click="toolMode = 'laser'"
              title="按住左键在当前页投射激光点"
            >
              <AppIcon name="laser" :size="14" /><span>激光笔</span>
            </button>
            <button
              class="pr-btn"
              :class="{ active: toolMode === 'ink' }"
              @click="toolMode = 'ink'"
              title="在幻灯片上实时绘制荧光标注并同步给观众"
            >
              <AppIcon name="pen" :size="14" /><span>荧光画笔</span>
            </button>
            <div v-if="toolMode === 'ink'" class="color-dots">
              <button
                v-for="c in ['#fbbf24', '#34d399', '#f87171', '#60a5fa']"
                :key="c"
                class="c-dot"
                :class="{ active: inkColor === c }"
                :style="{ background: c }"
                @click="inkColor = c"
              />
            </div>
            <button class="pr-btn" @click="sendCmd('ink-clear')" title="清除当前页标注 (C)">
              <AppIcon name="eraser" :size="14" />
            </button>
          </div>

          <div class="dock-group">
            <button
              v-if="curPage?.hasAnimation"
              class="pr-btn"
              :class="{ active: presState.playing }"
              @click="sendCmd('toggle-play')"
              title="播放/暂停本页动画 (S)"
            >
              <AppIcon :name="presState.playing ? 'pause' : 'play'" :size="13" />
              <span>{{ presState.playing ? '暂停' : '播放' }}</span>
            </button>
            <button v-if="curPage?.hasAnimation" class="pr-btn" @click="sendCmd('replay')" title="重播动画 (R)">
              <AppIcon name="replay" :size="13" />
            </button>
            <button class="pr-btn" :class="{ active: presState.blackout === 'black' }" @click="sendCmd('black')" title="黑屏 (B)">
              黑屏 B
            </button>
            <button class="pr-btn" :class="{ active: presState.blackout === 'white' }" @click="sendCmd('white')" title="白屏 (W)">
              白屏 W
            </button>
          </div>
        </div>
      </section>

      <!-- Right: Next Slide Preview + Speaker Notes -->
      <aside class="pr-side">
        <div class="side-card next-card">
          <div class="card-head">
            <span>下一页预览</span>
            <span v-if="nextPage" class="tr-badge">{{ nextTransitionLabel }}</span>
          </div>
          <div class="next-stage">
            <div v-show="nextPage" class="next-box" :style="nextAspectStyle">
              <canvas ref="nextCanvasRef" class="stage-canvas" />
            </div>
            <div v-if="!nextPage" class="next-end">
              <AppIcon name="check" :size="20" />
              <span>已是最后一页</span>
            </div>
          </div>
        </div>

        <div v-if="curPage?.hasVideo && mediaCaps && !mediaCaps.videoSupported" class="media-warn">
          <strong>Linux 视频解码插件缺失</strong>
          <p>{{ mediaCaps.installHint }}</p>
        </div>

        <div class="side-card notes-card">
          <div class="card-head">
            <span class="head-lbl"><AppIcon name="notes" :size="14" />演讲备注</span>
            <div class="note-zoom">
              <button class="mini-z" @click="noteFontSize = Math.max(12, noteFontSize - 2)">A−</button>
              <button class="mini-z" @click="noteFontSize = Math.min(26, noteFontSize + 2)">A+</button>
            </div>
          </div>
          <div class="notes-body" :style="{ fontSize: noteFontSize + 'px' }">
            <ul v-if="noteLines.length" class="notes-list">
              <li v-for="(line, i) in noteLines" :key="i">{{ line.replace(/^[-*•]\s*/, '') }}</li>
            </ul>
            <p v-else class="notes-empty">本页未编写演讲备注。在 .laydoc 页面中通过 speaker_notes="..." 添加提示词。</p>
          </div>
        </div>
      </aside>
    </div>

    <!-- Bottom Filmstrip with Real Slide Thumbnails -->
    <footer class="pr-strip">
      <button
        v-for="p in pages"
        :key="p.index"
        class="strip-item"
        :class="{ active: p.index === curIndex }"
        @click="sendCmd('go', { pageIndex: p.index })"
      >
        <div class="strip-thumb">
          <img v-if="thumbs[p.index]" :src="thumbs[p.index]" :alt="p.name" />
          <div v-else class="thumb-placeholder">P{{ p.index + 1 }}</div>
          <span class="strip-num">{{ p.index + 1 }}</span>
          <span v-if="p.pageTransition?.name && p.pageTransition.name !== 'none'" class="strip-tr">
            {{ p.pageTransition.name }}
          </span>
        </div>
        <span class="strip-name">{{ p.name }}</span>
      </button>
    </footer>
  </div>
</template>

<style scoped>
.presenter-root {
  position: fixed;
  inset: 0;
  z-index: 400;
  background: #0d1014;
  color: #e6ebf0;
  display: grid;
  grid-template-rows: 50px 1fr 94px;
  overflow: hidden;
  user-select: none;
}

.pr-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 0 16px;
  background: #14181f;
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}

.pr-seg { display: flex; align-items: center; gap: 8px; min-width: 0; }
.pr-title { font-size: 13.5px; font-weight: 600; color: #f2f5f8; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 240px; }
.pr-badge {
  font-size: 11px;
  padding: 2px 8px;
  border-radius: 999px;
  background: rgba(16, 164, 127, 0.16);
  color: #46dfb5;
  border: 1px solid rgba(16, 164, 127, 0.35);
}

.monitor-pill {
  display: flex;
  align-items: center;
  gap: 6px;
  background: #1b212a;
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 7px;
  padding: 0 8px;
  height: 30px;
}
.mon-select {
  background: transparent;
  border: none;
  color: #dbe3eb;
  font-size: 12px;
  outline: none;
  max-width: 230px;
}
.mon-select option { background: #14181f; color: #e6ebf0; }
.muted { color: #8c98a6; }

.pr-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 30px;
  padding: 0 10px;
  border-radius: 7px;
  background: #1b212a;
  border: 1px solid rgba(255, 255, 255, 0.1);
  color: #dbe3eb;
  font-size: 12px;
  font-weight: 500;
  transition: background 120ms, border-color 120ms, color 120ms;
}
.pr-btn:hover:not(:disabled) { background: #242c38; border-color: rgba(255, 255, 255, 0.18); }
.pr-btn:disabled { opacity: 0.42; cursor: not-allowed; }
.pr-btn.active { background: rgba(16, 164, 127, 0.2); border-color: #10a47f; color: #52e5bc; }
.pr-btn.primary { background: #10a47f; border-color: #10a47f; color: #fff; }
.pr-btn.primary:hover:not(:disabled) { background: #0e9271; }
.pr-btn.danger { background: rgba(239, 68, 68, 0.16); border-color: rgba(239, 68, 68, 0.4); color: #fca5a5; }
.pr-btn.danger:hover { background: rgba(239, 68, 68, 0.28); color: #fff; }

.timer-card {
  display: flex;
  align-items: center;
  gap: 8px;
  background: #1b212a;
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 8px;
  padding: 4px 8px;
}
.timer-card.warn { border-color: rgba(245, 158, 11, 0.55); }
.timer-card.overtime { border-color: rgba(239, 68, 68, 0.7); background: rgba(239, 68, 68, 0.12); }
.t-ctl { width: 22px; height: 22px; border-radius: 5px; display: flex; align-items: center; justify-content: center; background: rgba(255,255,255,0.06); color: #dbe3eb; }
.t-ctl:hover { background: rgba(255,255,255,0.12); }
.t-mid { display: flex; flex-direction: column; gap: 3px; min-width: 102px; }
.t-nums { display: flex; align-items: baseline; gap: 4px; font-family: var(--mono); font-size: 12px; }
.t-elapsed { font-weight: 700; color: #f8fafc; }
.timer-card.warn .t-elapsed { color: #fbbf24; }
.timer-card.overtime .t-elapsed { color: #f87171; }
.t-sep, .t-target { color: #7e8b99; font-size: 11px; }
.t-bar { height: 3px; border-radius: 2px; background: rgba(255, 255, 255, 0.1); overflow: hidden; }
.t-fill { display: block; height: 100%; background: #10a47f; transition: width 0.5s linear; }
.timer-card.warn .t-fill { background: #f59e0b; }
.timer-card.overtime .t-fill { background: #ef4444; }
.t-step { display: flex; gap: 2px; }
.t-mini { width: 20px; height: 20px; border-radius: 4px; color: #94a3b8; display: flex; align-items: center; justify-content: center; font-size: 12px; }
.t-mini:hover { background: rgba(255,255,255,0.1); color: #fff; }

.wall-clock { font-family: var(--mono); font-size: 12.5px; color: #9aa7b5; padding: 0 4px; }

.pr-body {
  display: grid;
  grid-template-columns: minmax(0, 1.55fr) minmax(300px, 0.92fr);
  gap: 14px;
  padding: 14px 16px;
  min-height: 0;
  overflow: hidden;
}

.pr-main {
  display: grid;
  grid-template-rows: auto 1fr auto;
  gap: 10px;
  min-height: 0;
}

.stage-meta {
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 12px;
  color: #9aa7b5;
}
.live-chip { display: inline-flex; align-items: center; gap: 6px; color: #46dfb5; font-weight: 500; }
.live-dot { width: 7px; height: 7px; border-radius: 50%; background: #10a47f; box-shadow: 0 0 8px #10a47f; }
.slide-name { font-family: var(--mono); color: #dbe3eb; }
.blackout-pill {
  margin-left: auto;
  padding: 2px 9px;
  border-radius: 999px;
  background: rgba(245, 158, 11, 0.16);
  color: #fcd34d;
  border: 1px solid rgba(245, 158, 11, 0.4);
}

.stage-wrap {
  display: flex;
  align-items: center;
  justify-content: center;
  background: #080a0d;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 12px;
  padding: 14px;
  min-height: 0;
  overflow: hidden;
}

.stage-box {
  position: relative;
  max-width: 100%;
  max-height: 100%;
  width: 100%;
  background: #000;
  border-radius: 6px;
  overflow: hidden;
  box-shadow: 0 18px 46px rgba(0, 0, 0, 0.65);
}
.stage-box.laser-cursor { cursor: crosshair; }
.stage-box.ink-cursor { cursor: cell; }

.stage-canvas { width: 100%; height: 100%; display: block; }

.ink-layer {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  pointer-events: none;
}

.laser-dot {
  position: absolute;
  width: 16px;
  height: 16px;
  margin: -8px 0 0 -8px;
  border-radius: 50%;
  background: radial-gradient(circle, #fff 0%, #ff3b30 42%, rgba(255, 59, 48, 0) 76%);
  box-shadow: 0 0 18px 6px rgba(255, 59, 48, 0.68);
  pointer-events: none;
}

.stage-veil {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 13px;
  font-weight: 600;
  pointer-events: none;
}
.stage-veil.black { background: rgba(0, 0, 0, 0.58); color: #e2e8f0; }
.stage-veil.white { background: rgba(255, 255, 255, 0.52); color: #111827; }

.pr-dock {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  flex-wrap: wrap;
  padding: 8px 12px;
  background: #14181f;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 10px;
}
.dock-group { display: flex; align-items: center; gap: 6px; }
.page-counter { font-family: var(--mono); font-size: 12.5px; color: #dbe3eb; min-width: 56px; text-align: center; }

.color-dots { display: flex; align-items: center; gap: 5px; padding: 0 4px; }
.c-dot {
  width: 16px;
  height: 16px;
  border-radius: 50%;
  border: 2px solid transparent;
  transition: transform 100ms;
}
.c-dot.active { border-color: #fff; transform: scale(1.15); }

.pr-side {
  display: flex;
  flex-direction: column;
  gap: 12px;
  min-height: 0;
}

.side-card {
  background: #14181f;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 12px;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}
.next-card { flex: 0 0 auto; }
.notes-card { flex: 1 1 auto; min-height: 0; }

.card-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 9px 12px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.07);
  font-size: 12px;
  font-weight: 600;
  color: #cbd5e1;
}
.head-lbl { display: inline-flex; align-items: center; gap: 6px; }
.tr-badge {
  font-family: var(--mono);
  font-size: 11px;
  padding: 2px 7px;
  border-radius: 999px;
  background: rgba(16, 164, 127, 0.16);
  color: #46dfb5;
}

.next-stage {
  padding: 12px;
  background: #0b0e12;
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 158px;
}
.next-box {
  width: 100%;
  max-height: 210px;
  background: #000;
  border-radius: 6px;
  overflow: hidden;
  border: 1px solid rgba(255, 255, 255, 0.08);
}
.next-end {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  color: #7e8b99;
  font-size: 12.5px;
}

.media-warn {
  padding: 10px 12px;
  border-radius: 10px;
  background: rgba(245, 158, 11, 0.12);
  border: 1px solid rgba(245, 158, 11, 0.4);
  font-size: 11.5px;
  color: #fde68a;
}
.media-warn p { margin: 4px 0 0; color: #fef3c7; opacity: 0.9; }

.note-zoom { display: flex; gap: 4px; }
.mini-z {
  padding: 2px 7px;
  border-radius: 5px;
  background: #1b212a;
  border: 1px solid rgba(255, 255, 255, 0.1);
  color: #cbd5e1;
  font-size: 11px;
}
.mini-z:hover { background: #262f3d; }

.notes-body {
  padding: 14px 16px;
  overflow-y: auto;
  line-height: 1.65;
  color: #e2e8f0;
  user-select: text;
}
.notes-list { margin: 0; padding-left: 18px; display: flex; flex-direction: column; gap: 8px; }
.notes-empty { color: #7b8896; font-size: 13px; margin: 0; }

.pr-strip {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 16px;
  background: #12161c;
  border-top: 1px solid rgba(255, 255, 255, 0.08);
  overflow-x: auto;
}

.strip-item {
  flex: 0 0 auto;
  width: 118px;
  display: flex;
  flex-direction: column;
  gap: 4px;
  text-align: left;
  opacity: 0.78;
  transition: opacity 120ms, transform 120ms;
}
.strip-item:hover { opacity: 1; }
.strip-item.active { opacity: 1; }

.strip-thumb {
  position: relative;
  height: 58px;
  border-radius: 6px;
  overflow: hidden;
  background: #0a0c10;
  border: 2px solid rgba(255, 255, 255, 0.12);
}
.strip-item.active .strip-thumb {
  border-color: #10a47f;
  box-shadow: 0 0 0 2px rgba(16, 164, 127, 0.28);
}
.strip-thumb img { width: 100%; height: 100%; object-fit: cover; display: block; }
.thumb-placeholder {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  font-family: var(--mono);
  font-size: 12px;
  color: #64748b;
}
.strip-num {
  position: absolute;
  left: 4px;
  top: 4px;
  padding: 1px 5px;
  border-radius: 4px;
  background: rgba(0, 0, 0, 0.72);
  color: #fff;
  font: 10px var(--mono);
}
.strip-tr {
  position: absolute;
  right: 4px;
  bottom: 4px;
  max-width: 78px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  padding: 1px 4px;
  border-radius: 4px;
  background: rgba(16, 164, 127, 0.85);
  color: #fff;
  font: 9.5px var(--mono);
}
.strip-name {
  font-size: 11px;
  color: #9aa7b5;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.strip-item.active .strip-name { color: #52e5bc; font-weight: 600; }
</style>
