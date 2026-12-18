<script setup>
import { ref, computed, watch, onMounted, onBeforeUnmount } from 'vue';
import AppIcon from './AppIcon.vue';
import { invoke, listen, fetchPageThumbnailUrl } from '../lib/ipc.js';

const props = defineProps({
  open: { type: Boolean, default: false },
  summary: { type: Object, default: null },
});

const emit = defineEmits(['close', 'toast']);

const FORMATS = [
  { id: 'pdf', label: 'PDF', kind: '矢量文档', icon: 'file' },
  { id: 'pptx', label: 'PPTX', kind: '演示文稿', icon: 'deck' },
  { id: 'svg', label: 'SVG', kind: '可缩放矢量', icon: 'sparkles' },
  { id: 'png', label: 'PNG', kind: '无损位图', icon: 'preview' },
  { id: 'jpeg', label: 'JPEG', kind: '有损位图', icon: 'preview' },
  { id: 'webp', label: 'WebP', kind: '现代位图', icon: 'preview' },
  { id: 'tiff', label: 'TIFF', kind: '印刷位图', icon: 'ruler' },
  { id: 'mp4', label: 'MP4', kind: 'H.264 视频', icon: 'play' },
  { id: 'gif', label: 'GIF', kind: '循环动图', icon: 'loop' },
];

const format = ref('pdf');
const scope = ref('all');
const dpi = ref(300);
const maxPixels = ref(1000000000);
const quality = ref(92);
const compression = ref('lzw');
const videoWidth = ref(1920);
const fps = ref(30);
const durationSec = ref(5);
const previewPageIdx = ref(0);
const previewThumbUrl = ref('');
const ffmpeg = ref({ available: false, version: null });
const activeJobId = ref(null);
const progress = ref({ percent: 0, message: '', done: false, error: null, outputs: [] });

const pages = computed(() => props.summary?.pages || []);
const isVideo = computed(() => format.value === 'mp4' || format.value === 'gif');
const activePageObj = computed(() => pages.value[previewPageIdx.value] || pages.value[0] || null);
const currentFmtMeta = computed(() => FORMATS.find((f) => f.id === format.value) || FORMATS[0]);

const pixelDims = computed(() => {
  const wMm = activePageObj.value?.width || 320;
  const hMm = activePageObj.value?.height || 180;
  if (isVideo.value) {
    const w = Math.floor(videoWidth.value / 2) * 2;
    const h = Math.floor((w / (wMm / Math.max(1, hMm))) / 2) * 2;
    return { w, h, label: `${w} × ${h} px · ${fps.value} FPS` };
  }
  const w = Math.round((wMm / 25.4) * dpi.value);
  const h = Math.round((hMm / 25.4) * dpi.value);
  return { w, h, label: `${w} × ${h} px` };
});

async function refreshPreviewThumb() {
  if (!props.summary?.pages?.length) return;
  try {
    previewThumbUrl.value = await fetchPageThumbnailUrl(props.summary.revision, previewPageIdx.value, 540);
  } catch {
    previewThumbUrl.value = '';
  }
}

watch(() => props.open, async (isOpen) => {
  if (!isOpen) return;
  previewPageIdx.value = props.summary?.activePage || 0;
  const p = activePageObj.value;
  if (p?.duration > 0) durationSec.value = Number(p.duration.toFixed(1));
  scope.value = pages.value.length > 1 ? 'all' : 'active';
  progress.value = { percent: 0, message: '', done: false, error: null, outputs: [] };
  ffmpeg.value = await invoke('probe_ffmpeg').catch(() => ({ available: false, version: null }));
  await refreshPreviewThumb();
});

watch(previewPageIdx, () => refreshPreviewThumb());

async function runExport() {
  const baseName = (props.summary?.docName || 'laymesh-export').replace(/[^\w\u4e00-\u9fa5.-]+/g, '-');
  const ext = format.value === 'jpeg' ? 'jpg' : format.value;
  const outputPath = await invoke('pick_export_path', { format: ext, defaultName: `${baseName}.${ext}` });
  if (!outputPath) return;

  progress.value = { percent: 5, message: '正在后台导出...', done: false, error: null, outputs: [] };
  try {
    activeJobId.value = await invoke('start_export', {
      req: {
        format: format.value,
        outputPath,
        scope: scope.value,
        pageIndex: previewPageIdx.value,
        dpi: Number(dpi.value) || 300,
        maxPixels: maxPixels.value >= 0 ? Math.floor(Number(maxPixels.value)) : 1000000000,
        quality: Number(quality.value) || 92,
        compression: format.value === 'tiff' ? compression.value : format.value === 'png' ? 'default' : null,
        width: Number(videoWidth.value) || 1920,
        fps: Number(fps.value) || 30,
        durationSec: Number(durationSec.value) || 5,
      },
    });
  } catch (err) {
    progress.value = { percent: 0, message: '导出失败', done: true, error: String(err), outputs: [] };
  }
}

async function packLmpk() {
  const baseName = (props.summary?.docName || 'project').replace(/[^\w\u4e00-\u9fa5.-]+/g, '-');
  const outPath = await invoke('pick_lmpk_save_path', { defaultName: `${baseName}.lmpk` });
  if (!outPath) return;
  try {
    await invoke('pack_to_lmpk', { outputPath: outPath });
    emit('toast', { kind: 'ok', title: '已打包专属工程包 (.lmpk)', detail: outPath.split(/[\\/]/).pop(), revealPath: outPath });
    emit('close');
  } catch (err) {
    emit('toast', { kind: 'error', title: '打包 .lmpk 失败', detail: String(err) });
  }
}

function cancelJob() {
  if (activeJobId.value != null) {
    invoke('cancel_export', { jobId: activeJobId.value }).catch(() => {});
  }
}

function reveal(path) {
  invoke('reveal_in_file_manager', { path }).catch(() => {});
}

let unlistenProgress = null;

onMounted(async () => {
  unlistenProgress = await listen('export:progress', (ev) => {
    const p = ev.payload;
    if (!p || p.jobId !== activeJobId.value) return;
    progress.value = p;
    if (p.done) {
      activeJobId.value = null;
      if (!p.error && !p.cancelled && p.outputs?.length) {
        emit('toast', {
          kind: 'ok',
          title: '导出已完成',
          detail: `${p.format.toUpperCase()} · ${p.outputs[0].split(/[\\/]/).pop()}`,
          revealPath: p.outputs[0],
        });
      }
    }
  });
});

onBeforeUnmount(() => {
  unlistenProgress?.();
  unlistenProgress = null;
});
</script>

<template>
  <div v-if="open" class="modal-backdrop" @pointerdown.self="emit('close')">
    <div class="export-modal" role="dialog" aria-modal="true" aria-label="导出中心">
      <!-- Header -->
      <div class="em-head">
        <div class="em-title-wrap">
          <div class="em-icon"><AppIcon name="export" :size="16" /></div>
          <div>
            <h3>导出中心</h3>
            <div class="em-sub">{{ summary?.docName || 'LayMesh' }}</div>
          </div>
        </div>
        <button class="btn" @click="packLmpk" title="打包为单文件可编辑工程包 (.lmpk)">
          <AppIcon name="package" :size="14" /><span>打包 .lmpk</span>
        </button>
        <button class="btn ghost icon-only" @click="emit('close')"><AppIcon name="close" :size="16" /></button>
      </div>

      <!-- Dual-Column Body -->
      <div class="em-body">
        <!-- Left Column: Live Thumbnail + Physical->Pixel Conversion + Progress -->
        <div class="em-left">
          <div class="em-sec-head">
            <span>页面预览</span>
            <div v-if="pages.length > 1" class="pager">
              <button class="btn ghost icon-only" style="width:22px;height:22px;" :disabled="previewPageIdx <= 0" @click="previewPageIdx--">
                <AppIcon name="chevron-left" :size="12" />
              </button>
              <span class="pager-num">{{ String(previewPageIdx + 1).padStart(2, '0') }} / {{ String(pages.length).padStart(2, '0') }}</span>
              <button class="btn ghost icon-only" style="width:22px;height:22px;" :disabled="previewPageIdx >= pages.length - 1" @click="previewPageIdx++">
                <AppIcon name="chevron-right" :size="12" />
              </button>
            </div>
          </div>

          <div class="em-preview-box">
            <img v-if="previewThumbUrl" :src="previewThumbUrl" alt="预览缩略图" />
            <div v-else class="em-ph">准备预览…</div>
          </div>

          <div class="em-calc-card">
            <div class="calc-label"><AppIcon name="ruler" :size="13" /><span>物理尺寸换算</span></div>
            <div class="calc-eq">
              <span>{{ (activePageObj?.width || 320).toFixed(0) }} × {{ (activePageObj?.height || 180).toFixed(0) }} mm</span>
              <span class="calc-arrow">→</span>
              <strong class="calc-px">{{ pixelDims.label }}</strong>
            </div>
            <div class="calc-sub">
              <template v-if="isVideo">FFmpeg {{ ffmpeg.available ? '已就绪' : '未安装' }} · {{ durationSec }}s</template>
              <template v-else>@ {{ dpi }} DPI · {{ scope === 'all' && pages.length > 1 ? `${pages.length} 页` : '单页' }}</template>
            </div>
          </div>

          <div v-if="progress.message || progress.error" class="em-prog-card">
            <div class="prog-top">
              <span :class="{ err: Boolean(progress.error) }">{{ progress.error || progress.message }}</span>
              <span class="prog-pct">{{ progress.percent }}%</span>
            </div>
            <div class="prog-track"><div class="prog-fill" :style="{ width: `${progress.percent}%` }" /></div>
            <button v-if="progress.outputs?.length" class="btn ghost" style="align-self:flex-start;margin-top:4px;height:24px;font-size:11.5px;" @click="reveal(progress.outputs[0])">
              <AppIcon name="folder" :size="13" /><span>在文件管理器显示</span>
            </button>
          </div>
        </div>

        <!-- Right Column: 3x3 Format Cards + Parameters -->
        <div class="em-right">
          <div class="em-sec-head">
            <span>文件格式</span>
            <span class="muted">{{ currentFmtMeta.kind }}</span>
          </div>
          <div class="fmt-grid">
            <button
              v-for="f in FORMATS"
              :key="f.id"
              class="fmt-card"
              :class="{ active: format === f.id }"
              @click="format = f.id"
            >
              <AppIcon :name="f.icon" :size="15" />
              <span>{{ f.label }}</span>
              <span v-if="format === f.id" class="fmt-dot" />
            </button>
          </div>

          <div class="em-sec-head" style="margin-top:14px;"><span>导出参数</span></div>
          <div class="param-rows">
            <label v-if="!isVideo && pages.length > 1" class="prow">
              <span>页面范围</span>
              <select v-model="scope">
                <option value="all">全部页面（共 {{ pages.length }} 页）</option>
                <option value="active">仅当前预览页（第 {{ previewPageIdx + 1 }} 页）</option>
              </select>
            </label>
            <label v-if="!isVideo" class="prow">
              <span>输出分辨率</span>
              <select v-model.number="dpi">
                <option :value="96">96 DPI（屏幕）</option>
                <option :value="150">150 DPI（高清）</option>
                <option :value="300">300 DPI（印刷标准）</option>
                <option :value="600">600 DPI（期刊出版）</option>
                <option :value="1200">1200 DPI（超清出版）</option>
              </select>
            </label>
            <label v-if="!isVideo" class="prow">
              <span>像素安全上限（0 不限）</span>
              <input v-model.number="maxPixels" type="number" min="0" step="100000000" />
            </label>
            <label v-if="format === 'jpeg' || format === 'webp'" class="prow">
              <span>压缩画质</span>
              <input v-model.number="quality" type="number" min="1" max="100" />
            </label>
            <label v-if="format === 'tiff'" class="prow">
              <span>TIFF 压缩</span>
              <select v-model="compression">
                <option value="lzw">LZW 无损</option>
                <option value="deflate">Deflate 无损</option>
                <option value="none">无压缩</option>
              </select>
            </label>
            <template v-if="isVideo">
              <label class="prow">
                <span>视频宽度</span>
                <select v-model.number="videoWidth">
                  <option :value="1280">1280 (720p)</option>
                  <option :value="1920">1920 (1080p)</option>
                  <option :value="3840">3840 (4K UHD)</option>
                </select>
              </label>
              <label class="prow">
                <span>帧率 (FPS)</span>
                <select v-model.number="fps">
                  <option :value="15">15 FPS</option>
                  <option :value="24">24 FPS</option>
                  <option :value="30">30 FPS</option>
                  <option :value="60">60 FPS</option>
                </select>
              </label>
              <label class="prow">
                <span>时长 (秒)</span>
                <input v-model.number="durationSec" type="number" min="0.5" max="300" step="0.5" />
              </label>
            </template>
          </div>
        </div>
      </div>

      <!-- Footer -->
      <div class="em-foot">
        <span class="em-foot-note">原子写入，支持随时取消</span>
        <div class="em-foot-btns">
          <button v-if="activeJobId != null" class="btn danger" @click="cancelJob">取消导出</button>
          <button class="btn" @click="emit('close')">关闭</button>
          <button
            class="btn primary"
            :disabled="activeJobId != null || (isVideo && !ffmpeg.available)"
            @click="runExport"
          >
            <AppIcon name="export" :size="14" /><span>导出 {{ format.toUpperCase() }}</span>
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.modal-backdrop {
  position: fixed;
  inset: 0;
  z-index: 600;
  background: rgba(8, 10, 14, 0.65);
  backdrop-filter: blur(6px);
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 20px;
}
.export-modal {
  width: 780px;
  max-width: 96vw;
  background: var(--panel);
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow);
  display: flex;
  flex-direction: column;
  overflow: hidden;
}
.em-head {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 14px 18px;
  border-bottom: 1px solid var(--line);
}
.em-title-wrap { display: flex; align-items: center; gap: 10px; flex: 1; }
.em-icon {
  width: 32px;
  height: 32px;
  border-radius: 8px;
  background: var(--brand-soft);
  color: var(--brand-text);
  display: flex;
  align-items: center;
  justify-content: center;
}
.em-head h3 { font-size: 15px; font-weight: 600; }
.em-sub { font: 11.5px/1.3 var(--mono); color: var(--subtle); }

.em-body {
  display: grid;
  grid-template-columns: 1fr 1.12fr;
  gap: 18px;
  padding: 18px;
}
.em-left, .em-right { display: flex; flex-direction: column; gap: 10px; }
.em-sec-head { display: flex; align-items: center; justify-content: space-between; font-size: 12px; font-weight: 600; color: var(--muted); }
.em-sec-head .muted { font-weight: 400; color: var(--subtle); }

.pager { display: inline-flex; align-items: center; gap: 4px; }
.pager-num { font: 11.5px/1 var(--mono); color: var(--text); }

.em-preview-box {
  aspect-ratio: 16 / 9;
  border-radius: var(--radius);
  overflow: hidden;
  background: var(--bg);
  border: 1px solid var(--line);
  display: flex;
  align-items: center;
  justify-content: center;
}
.em-preview-box img { width: 100%; height: 100%; object-fit: contain; display: block; }
.em-ph { font-size: 12px; color: var(--subtle); }

.em-calc-card {
  padding: 10px 12px;
  border-radius: var(--radius);
  background: var(--float);
  border: 1px solid var(--line);
  display: flex;
  flex-direction: column;
  gap: 5px;
}
.calc-label { display: flex; align-items: center; gap: 6px; font-size: 11.5px; color: var(--subtle); }
.calc-eq { display: flex; align-items: baseline; gap: 8px; font: 13px/1.3 var(--mono); flex-wrap: wrap; }
.calc-arrow { color: var(--subtle); }
.calc-px { color: var(--brand-text); }
.calc-sub { font: 11px/1.3 var(--mono); color: var(--subtle); }

.em-prog-card {
  padding: 9px 11px;
  border-radius: var(--radius);
  background: var(--float);
  border: 1px solid var(--line);
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.prog-top { display: flex; justify-content: space-between; font-size: 11.5px; color: var(--text); }
.prog-top .err { color: var(--danger); }
.prog-pct { font-family: var(--mono); color: var(--brand-text); }
.prog-track { height: 5px; border-radius: 99px; background: var(--bg); overflow: hidden; }
.prog-fill { height: 100%; background: var(--brand); transition: width 0.16s var(--ease); }

.fmt-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; }
.fmt-card {
  position: relative;
  height: 40px;
  padding: 0 10px;
  border-radius: var(--radius);
  background: var(--float);
  border: 1px solid var(--line);
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 12.5px;
  font-weight: 500;
  color: var(--muted);
  transition: all 0.14s var(--ease);
}
.fmt-card:hover { border-color: var(--line-strong); color: var(--text); }
.fmt-card.active {
  background: var(--brand-soft);
  border-color: var(--brand);
  color: var(--brand-text);
}
.fmt-dot { position: absolute; top: 6px; right: 6px; width: 5px; height: 5px; border-radius: 50%; background: var(--highlight); }

.param-rows { display: flex; flex-direction: column; gap: 8px; }
.prow {
  display: grid;
  grid-template-columns: 96px 1fr;
  align-items: center;
  gap: 10px;
  font-size: 12.5px;
  color: var(--muted);
}
.prow select, .prow input {
  height: 32px;
  padding: 0 10px;
  border-radius: var(--radius);
  background: var(--bg);
  border: 1px solid var(--line);
  color: var(--text);
}

.em-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 18px;
  border-top: 1px solid var(--line);
  background: var(--float);
}
.em-foot-note { font-size: 11.5px; color: var(--subtle); }
.em-foot-btns { display: flex; align-items: center; gap: 8px; }
</style>
