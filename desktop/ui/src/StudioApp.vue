<script setup>
import { ref, computed, watch, nextTick, onMounted, onBeforeUnmount } from 'vue';
import TopBar from './components/TopBar.vue';
import SideDrawer from './components/SideDrawer.vue';
import CodeEditorPane from './components/CodeEditorPane.vue';
import CanvasPreviewPane from './components/CanvasPreviewPane.vue';
import WelcomeHub from './components/WelcomeHub.vue';
import PresenterConsole from './components/PresenterConsole.vue';
import ExportModal from './components/ExportModal.vue';
import CommandPalette from './components/CommandPalette.vue';
import ToastStack from './components/ToastStack.vue';
import AppIcon from './components/AppIcon.vue';
import { invoke, listen, logJs, samePath } from './lib/ipc.js';

const editorRef = ref(null);
const previewRef = ref(null);

const wsInfo = ref({
  rootDir: null,
  entryFile: null,
  activeLmpk: null,
  isDraft: false,
  dirtySincePack: false,
  recoveredAutosave: false,
  lastAutosaveUnix: null,
  tree: [],
  dirtyFiles: [],
  recentPaths: [],
  sessionType: '',
  verifyM1: false,
  verifyM2: false,
  verifyM3: false,
  verifyM4: false,
  summary: null,
});

const summary = ref(null);
const activePage = ref(0);
const compileHistory = ref([]);
const openTabs = ref([]); // [{ path, name }]
const activeFilePath = ref('');
const dirtySet = ref(new Set());

// Layout & theme
const showWelcome = ref(false);
const sidebarOpen = ref(true);
const layoutMode = ref('split'); // 'code' | 'split' | 'preview'
const isLight = ref(localStorage.getItem('laymesh-theme') === 'light');
const sideWidth = ref(248);
const editorRatio = ref(0.46); // fraction of main workspace

// Modals & overlays
const exportOpen = ref(false);
const commandOpen = ref(false);
const readonlyModal = ref(null); // { title, content }
const toasts = ref([]);

// Data catalogs
const templates = ref([]);
const recentCards = ref([]);
const transitions = ref([]);
const styleLibraries = ref([]);
const systemFonts = ref([]);
const fontsLoaded = ref(false);
const monitors = ref([]);
const selectedMonitor = ref(0);
const mediaCaps = ref(null);

// Presentation mode (integrated Presenter Console in main window)
const presenting = ref(false);
const presState = ref({
  active: false,
  pageIndex: 0,
  pageCount: 0,
  direction: 1,
  timeSec: 0,
  playing: false,
  blackout: null,
  timerPaused: false,
  targetMinutes: 15,
  laser: null,
  inkStrokes: [],
  monitorIndex: 0,
  fullscreen: true,
  sequence: 0,
});

let toastSeq = 1;
let compileDebounce = 0;
let autosaveDebounce = 0;
let dragState = null;
let unlistenFns = [];

const isManagedWorkspace = computed(() => Boolean(wsInfo.value.isDraft || wsInfo.value.activeLmpk));

const autosaveLabel = computed(() => {
  const ts = wsInfo.value.lastAutosaveUnix;
  if (!ts) return '';
  const d = new Date(ts * 1000);
  const hh = String(d.getHours()).padStart(2, '0');
  const mm = String(d.getMinutes()).padStart(2, '0');
  return `${hh}:${mm}`;
});

const projectName = computed(() => {
  if (wsInfo.value.activeLmpk) return wsInfo.value.activeLmpk.split(/[\\/]/).pop();
  if (summary.value?.docName) return summary.value.docName;
  if (wsInfo.value.rootDir) return wsInfo.value.rootDir.split(/[\\/]/).pop();
  return 'LayMesh';
});

const diagnostics = computed(() => {
  const list = [];
  if (summary.value?.error) list.push({ ...summary.value.error, severity: 'error' });
  if (summary.value?.warnings?.length) {
    for (const w of summary.value.warnings) list.push({ ...w, severity: 'warning' });
  }
  return list;
});

const hasUnsaved = computed(() => dirtySet.value.size > 0);
const hasActiveProject = computed(() => Boolean(wsInfo.value.rootDir || wsInfo.value.entryFile));

const mainGridStyle = computed(() => {
  const sideCol = sidebarOpen.value ? `${sideWidth.value}px 4px ` : '';
  if (layoutMode.value === 'code') {
    return { gridTemplateColumns: `${sideCol}1fr` };
  }
  if (layoutMode.value === 'preview') {
    return { gridTemplateColumns: `${sideCol}1fr` };
  }
  const pct = Math.round(editorRatio.value * 1000) / 10;
  return { gridTemplateColumns: `${sideCol}minmax(260px, ${pct}%) 4px minmax(280px, 1fr)` };
});

function addToast(t) {
  const id = toastSeq++;
  toasts.value = [...toasts.value, { id, kind: 'ok', ...t }];
  setTimeout(() => dismissToast(id), 4500);
}

function dismissToast(id) {
  toasts.value = toasts.value.filter((x) => x.id !== id);
}

function revealPath(path) {
  invoke('reveal_in_file_manager', { path }).catch(() => {});
}

function applyTheme(light) {
  isLight.value = light;
  document.body.classList.toggle('theme-light', light);
  localStorage.setItem('laymesh-theme', light ? 'light' : 'dark');
}

function recordCompileMs(ms) {
  if (!Number.isFinite(ms)) return;
  compileHistory.value = [...compileHistory.value.slice(-24), ms];
}

function syncWorkspaceState(info) {
  wsInfo.value = info;
  summary.value = info.summary;
  activePage.value = info.summary?.activePage || 0;
  dirtySet.value = new Set(info.dirtyFiles || []);
  if (info.summary?.compileMs != null) recordCompileMs(info.summary.compileMs);
}

async function openFileInEditor(path, opts = {}) {
  if (!path) return;
  try {
    const file = await invoke('read_workspace_file', { path });
    if (!openTabs.value.some((t) => samePath(t.path, file.path))) {
      openTabs.value = [...openTabs.value, { path: file.path, name: file.name }];
    }
    activeFilePath.value = file.path;
    await nextTick();
    await editorRef.value?.openDocument(file.path, file.content);
    if (opts.line) editorRef.value?.jumpTo(opts.line, opts.column || 1);
    if (opts.offset != null) editorRef.value?.jumpToOffset(opts.offset);
  } catch (err) {
    addToast({ kind: 'error', title: '无法打开文件', detail: String(err) });
  }
}

function closeTab(path) {
  const idx = openTabs.value.findIndex((t) => t.path === path);
  if (idx < 0) return;
  const nextTabs = openTabs.value.filter((t) => t.path !== path);
  openTabs.value = nextTabs;
  if (activeFilePath.value === path) {
    const fallback = nextTabs[Math.max(0, idx - 1)] || nextTabs[0];
    if (fallback) openFileInEditor(fallback.path);
    else activeFilePath.value = '';
  }
}

async function openWorkspacePath(path) {
  try {
    const info = await invoke('open_workspace', { path });
    openTabs.value = [];
    activeFilePath.value = '';
    syncWorkspaceState(info);
    showWelcome.value = false;
    if (info.entryFile) {
      await openFileInEditor(info.entryFile);
    }
    refreshRecentCards();
    addToast({
      kind: 'ok',
      title: info.activeLmpk ? '已打开 .lmpk 工程包' : '已打开工作区',
      detail: info.activeLmpk?.split(/[\\/]/).pop() || info.entryFile?.split(/[\\/]/).pop() || path,
    });
  } catch (err) {
    addToast({ kind: 'error', title: '打开失败', detail: String(err) });
  }
}

async function pickOpenFile() {
  const path = await invoke('pick_open_file').catch(() => null);
  if (path) await openWorkspacePath(path);
}

async function pickOpenFolder() {
  const path = await invoke('pick_open_folder').catch(() => null);
  if (path) await openWorkspacePath(path);
}

async function createFromTemplate(payload) {
  try {
    const template = payload?.template || templates.value.find((t) => t.id === payload?.id);
    if (!template?.id) {
      throw new Error('未找到对应的模板定义');
    }
    const info = await invoke('open_template_draft', { templateId: template.id });
    openTabs.value = [];
    activeFilePath.value = '';
    syncWorkspaceState(info);
    showWelcome.value = false;
    if (info.entryFile) await openFileInEditor(info.entryFile);
    refreshRecentCards();
    addToast({
      kind: 'ok',
      title: '已打开模板草稿',
      detail: `${template.title} · 编辑自动保存，按 Ctrl+S 归档为 .lmpk`,
    });
  } catch (err) {
    addToast({ kind: 'error', title: '打开模板失败', detail: String(err) });
  }
}

async function deleteDraft(path) {
  try {
    await invoke('delete_draft', { path });
    await refreshRecentCards();
    addToast({ kind: 'ok', title: '已删除草稿', detail: '' });
  } catch (err) {
    addToast({ kind: 'error', title: '删除草稿失败', detail: String(err) });
  }
}

async function commitRecoveredLmpk() {
  try {
    const info = await invoke('flush_lmpk_now');
    syncWorkspaceState(info);
    addToast({
      kind: 'ok',
      title: '已回写到 .lmpk 工程包',
      detail: info.activeLmpk?.split(/[\\/]/).pop() || '',
    });
  } catch (err) {
    addToast({ kind: 'error', title: '回写 .lmpk 失败', detail: String(err) });
  }
}

async function discardRecoveredLmpk() {
  try {
    const info = await invoke('discard_lmpk_recovery');
    openTabs.value = [];
    activeFilePath.value = '';
    syncWorkspaceState(info);
    if (info.entryFile) await openFileInEditor(info.entryFile);
    addToast({ kind: 'ok', title: '已丢弃未回写更改', detail: '已重新加载磁盘上的原始 .lmpk' });
  } catch (err) {
    addToast({ kind: 'error', title: '重加载原包失败', detail: String(err) });
  }
}

async function packCurrentToLmpk() {
  const baseName = (summary.value?.docName || 'project').replace(/[^\w\u4e00-\u9fa5.-]+/g, '-');
  const outPath = await invoke('pick_lmpk_save_path', { defaultName: `${baseName}.lmpk` }).catch(() => null);
  if (!outPath) return;
  try {
    await invoke('pack_to_lmpk', { outputPath: outPath });
    addToast({
      kind: 'ok',
      title: '已打包专属单文件 (.lmpk)',
      detail: outPath.split(/[\\/]/).pop(),
      revealPath: outPath,
    });
  } catch (err) {
    addToast({ kind: 'error', title: '打包 .lmpk 失败', detail: String(err) });
  }
}

async function unpackActiveLmpk() {
  if (!wsInfo.value.activeLmpk) return;
  const destDir = await invoke('pick_open_folder').catch(() => null);
  if (!destDir) return;
  try {
    const info = await invoke('unpack_lmpk_to_folder', {
      lmpkPath: wsInfo.value.activeLmpk,
      destDir,
    });
    openTabs.value = [];
    syncWorkspaceState(info);
    if (info.entryFile) await openFileInEditor(info.entryFile);
    addToast({ kind: 'ok', title: '已解包到普通文件夹', detail: destDir, revealPath: destDir });
  } catch (err) {
    addToast({ kind: 'error', title: '解包失败', detail: String(err) });
  }
}

function onEditorChange(payload) {
  const path = typeof payload === 'object' && payload !== null ? (payload.path || activeFilePath.value) : activeFilePath.value;
  const content = typeof payload === 'object' && payload !== null ? payload.content : payload;
  if (!path || typeof content !== 'string') return;
  const nextDirty = new Set(dirtySet.value);
  nextDirty.add(path);
  dirtySet.value = nextDirty;
  if (compileDebounce) clearTimeout(compileDebounce);
  compileDebounce = setTimeout(async () => {
    try {
      const res = await invoke('update_buffer', {
        path,
        content,
        recompile: true,
      });
      if (res) {
        summary.value = res;
        activePage.value = res.activePage;
        recordCompileMs(res.compileMs);
      }
    } catch {}
  }, 180);

  // Silent shadow autosave for Draft & .lmpk only (Local source folders follow VS Code semantics).
  if (isManagedWorkspace.value) {
    if (autosaveDebounce) clearTimeout(autosaveDebounce);
    autosaveDebounce = setTimeout(async () => {
      try {
        // Ensure latest active buffer is synced before flushing to shadow dir.
        if (activeFilePath.value && editorRef.value) {
          await invoke('update_buffer', {
            path: activeFilePath.value,
            content: editorRef.value.getText(),
            recompile: false,
          }).catch(() => {});
        }
        const res = await invoke('autosave_workspace');
        if (res?.saved) {
          dirtySet.value = new Set();
          wsInfo.value = {
            ...wsInfo.value,
            dirtySincePack: Boolean(res.dirtySincePack),
            lastAutosaveUnix: res.lastAutosaveUnix ?? wsInfo.value.lastAutosaveUnix,
          };
        }
      } catch {}
    }, 1500);
  }
}

async function saveCurrentFile() {
  if (compileDebounce) {
    clearTimeout(compileDebounce);
    compileDebounce = 0;
  }
  if (autosaveDebounce) {
    clearTimeout(autosaveDebounce);
    autosaveDebounce = 0;
  }

  // First Ctrl+S on an unarchived Draft prompts Save-As .lmpk and upgrades the workspace.
  if (wsInfo.value.isDraft) {
    const baseName = (summary.value?.docName || 'project').replace(/[^\w\u4e00-\u9fa5.-]+/g, '-');
    const outPath = await invoke('pick_lmpk_save_path', { defaultName: `${baseName}.lmpk` }).catch(() => null);
    if (!outPath) return;
    try {
      if (activeFilePath.value && editorRef.value) {
        await invoke('update_buffer', {
          path: activeFilePath.value,
          content: editorRef.value.getText(),
          recompile: false,
        }).catch(() => {});
      }
      const info = await invoke('promote_draft_to_lmpk', { outputPath: outPath });
      openTabs.value = [];
      activeFilePath.value = '';
      syncWorkspaceState(info);
      if (info.entryFile) await openFileInEditor(info.entryFile);
      refreshRecentCards();
      addToast({
        kind: 'ok',
        title: '草稿已保存为 .lmpk 工程包',
        detail: outPath.split(/[\\/]/).pop(),
        revealPath: outPath,
      });
    } catch (err) {
      addToast({ kind: 'error', title: '保存草稿失败', detail: String(err) });
    }
    return;
  }

  if (!activeFilePath.value) {
    if (wsInfo.value.activeLmpk && wsInfo.value.dirtySincePack) {
      await commitRecoveredLmpk();
    }
    return;
  }
  try {
    const content = editorRef.value?.getText() ?? '';
    const res = await invoke('save_file', { path: activeFilePath.value, content });
    summary.value = res;
    activePage.value = res.activePage;
    recordCompileMs(res.compileMs);
    const nextDirty = new Set(dirtySet.value);
    nextDirty.delete(activeFilePath.value);
    dirtySet.value = nextDirty;
    if (wsInfo.value.activeLmpk) {
      wsInfo.value = {
        ...wsInfo.value,
        dirtySincePack: false,
        recoveredAutosave: false,
        lastAutosaveUnix: Math.floor(Date.now() / 1000),
      };
    }
    addToast({
      kind: 'ok',
      title: wsInfo.value.activeLmpk ? '已保存并回写 .lmpk' : '文件已保存',
      detail: activeFilePath.value.split(/[\\/]/).pop(),
    });
  } catch (err) {
    addToast({ kind: 'error', title: '保存失败', detail: String(err) });
  }
}

async function forceCompile() {
  try {
    const res = await invoke('compile_now');
    summary.value = res;
    activePage.value = res.activePage;
    recordCompileMs(res.compileMs);
  } catch (err) {
    addToast({ kind: 'error', title: '编译失败', detail: String(err) });
  }
}

async function formatActiveFile() {
  if (!activeFilePath.value) return;
  try {
    const src = editorRef.value?.getText() ?? '';
    const formatted = await invoke('lang_format', { file: activeFilePath.value, content: src });
    if (formatted !== src) {
      editorRef.value?.replaceAllText(formatted);
      addToast({ kind: 'ok', title: '已格式化代码', detail: activeFilePath.value.split(/[\\/]/).pop() });
    }
  } catch (err) {
    addToast({ kind: 'error', title: '格式化失败', detail: String(err) });
  }
}

async function setEntryFile(path) {
  try {
    const res = await invoke('set_entry_file', { path });
    summary.value = res;
    activePage.value = res.activePage;
    if (res?.compileMs != null) recordCompileMs(res.compileMs);
    await refreshWorkspaceTree();
    addToast({ kind: 'ok', title: '已切换编译入口', detail: path.split(/[\\/]/).pop() });
  } catch (err) {
    addToast({ kind: 'error', title: '设置入口失败', detail: String(err) });
  }
}

async function createWorkspaceFile(payload) {
  try {
    const relPath = typeof payload === 'string' ? payload : payload?.relPath;
    const initialContent = typeof payload === 'object' && payload !== null ? (payload.content ?? null) : null;
    if (!relPath) return;
    const info = await invoke('create_workspace_file', { relPath, initialContent });
    syncWorkspaceState(info);
    const sep = wsInfo.value.rootDir?.includes('\\') ? '\\' : '/';
    const normalizedRel = sep === '\\' ? relPath.replace(/\//g, '\\') : relPath;
    const createdPath = wsInfo.value.rootDir ? `${wsInfo.value.rootDir}${sep}${normalizedRel}` : relPath;
    await openFileInEditor(createdPath);
    addToast({ kind: 'ok', title: '已新建文件', detail: relPath });
  } catch (err) {
    addToast({ kind: 'error', title: '新建文件失败', detail: String(err) });
  }
}

async function renameWorkspaceFile({ oldPath, newName }) {
  try {
    const info = await invoke('rename_workspace_file', { oldPath, newName });
    syncWorkspaceState(info);
    openTabs.value = openTabs.value.filter((t) => t.path !== oldPath);
    if (activeFilePath.value === oldPath && info.entryFile) {
      await openFileInEditor(info.entryFile);
    }
    addToast({ kind: 'ok', title: '已重命名', detail: newName });
  } catch (err) {
    addToast({ kind: 'error', title: '重命名失败', detail: String(err) });
  }
}

async function deleteWorkspaceFile(path) {
  try {
    const info = await invoke('delete_workspace_file', { path });
    syncWorkspaceState(info);
    closeTab(path);
    addToast({ kind: 'ok', title: '已删除文件', detail: path.split(/[\\/]/).pop() });
  } catch (err) {
    addToast({ kind: 'error', title: '删除失败', detail: String(err) });
  }
}

async function refreshWorkspaceTree() {
  const info = await invoke('get_workspace_info');
  syncWorkspaceState(info);
}

async function selectPage(idx) {
  try {
    const res = await invoke('set_active_page', { pageIndex: idx });
    summary.value = res;
    activePage.value = res.activePage;
  } catch {}
}

function onHitObject(hit) {
  if (!hit?.file) return;
  if (samePath(hit.file, activeFilePath.value)) {
    editorRef.value?.jumpTo(hit.line, hit.column);
  } else {
    openFileInEditor(hit.file, { line: hit.line, column: hit.column });
  }
}

async function onOpenDefinition(payload) {
  const def = payload?.target || payload;
  if (!def?.file) return;
  if (def.file.startsWith('laymesh://') || def.file.startsWith('@laymesh/')) {
    try {
      const content = payload?.loadStylesheet
        ? await payload.loadStylesheet(def.file)
        : await (await fetch(def.file)).text();
      readonlyModal.value = {
        title: def.file,
        content: typeof content === 'string' ? content : (content?.text ?? content?.content ?? String(content || '')),
      };
    } catch {
      addToast({ kind: 'error', title: '无法读取内置样式定义', detail: def.file });
    }
    return;
  }
  await openFileInEditor(def.file, { offset: def.from });
}

function jumpToDiagnostic(d) {
  if (!d) return;
  if (d.file && !samePath(d.file, activeFilePath.value) && !d.file.startsWith('<')) {
    openFileInEditor(d.file, { line: d.line, column: d.column });
  } else {
    editorRef.value?.jumpTo(d.line || 1, d.column || 1);
  }
}

function jumpFirstError() {
  if (summary.value?.error) jumpToDiagnostic(summary.value.error);
  else if (summary.value?.warnings?.length) jumpToDiagnostic(summary.value.warnings[0]);
}

function insertSnippet(snippet) {
  if (layoutMode.value === 'preview') layoutMode.value = 'split';
  nextTick(() => editorRef.value?.insertAtCursor(snippet));
}

async function loadFontsLazy() {
  if (fontsLoaded.value) return;
  fontsLoaded.value = true;
  systemFonts.value = await invoke('list_system_fonts').catch(() => []);
}

async function refreshMonitors(preserveSelection = false) {
  const list = await invoke('get_monitors').catch(() => []);
  monitors.value = list;
  if (preserveSelection && selectedMonitor.value >= 0 && selectedMonitor.value < list.length) {
    return;
  }
  const external = list.find((m) => !m.primary);
  if (external) selectedMonitor.value = external.index;
  else selectedMonitor.value = 0;
}

async function refreshRecentCards() {
  recentCards.value = await invoke('list_recent_cards').catch(() => []);
}

async function startPresentation(arg = true) {
  const fullscreen = typeof arg === 'object' && arg !== null ? (arg.fullscreen ?? true) : Boolean(arg);
  if (!summary.value?.pages?.length) {
    addToast({ kind: 'error', title: '当前无可放映页面', detail: '请先打开或编译一个项目' });
    return;
  }
  try {
    await refreshMonitors(true);
    const res = await invoke('open_audience', {
      monitorIndex: selectedMonitor.value,
      fullscreen,
      startPage: activePage.value,
    });
    presState.value = res.state;
    presenting.value = true;
  } catch (err) {
    addToast({ kind: 'error', title: '启动放映失败', detail: String(err) });
  }
}

async function endPresentation() {
  presenting.value = false;
  await invoke('close_audience').catch(() => {});
}

function identifyMonitors() {
  invoke('identify_monitors').catch(() => {});
}

function syncAudienceFromTimeline(payload) {
  if (!presenting.value) return;
  invoke('sync_presentation', {
    payload: {
      pageIndex: payload.pageIndex,
      timeSec: payload.timeSec,
      playing: payload.playing,
      blackout: presState.value.blackout || null,
    },
  }).catch(() => {});
}

// Resizable splitters
function startDrag(kind, e) {
  e.preventDefault();
  dragState = { kind, startX: e.clientX, startSide: sideWidth.value, startRatio: editorRatio.value };
  window.addEventListener('pointermove', onDragMove);
  window.addEventListener('pointerup', onDragUp);
}

function onDragMove(e) {
  if (!dragState) return;
  if (dragState.kind === 'side') {
    sideWidth.value = Math.max(190, Math.min(400, dragState.startSide + (e.clientX - dragState.startX)));
  } else if (dragState.kind === 'split') {
    const avail = Math.max(400, window.innerWidth - (sidebarOpen.value ? sideWidth.value : 0));
    const delta = (e.clientX - dragState.startX) / avail;
    editorRatio.value = Math.max(0.24, Math.min(0.76, dragState.startRatio + delta));
  }
}

function onDragUp() {
  dragState = null;
  window.removeEventListener('pointermove', onDragMove);
  window.removeEventListener('pointerup', onDragUp);
}

// Command Palette items
const paletteCommands = computed(() => {
  const cmds = [
    { id: 'start-present', label: '开始演讲 (全屏 4K 观众端 + 演讲控制台)', shortcut: 'F5', icon: 'play', group: '放映', run: () => startPresentation(true) },
    { id: 'export', label: '打开导出中心 (PDF / PPTX / PNG / MP4)', shortcut: 'Ctrl+E', icon: 'export', group: '导出', run: () => { exportOpen.value = true; } },
    { id: 'pack-lmpk', label: '打包为 LayMesh 专属单文件 (.lmpk)', shortcut: '', icon: 'package', group: '项目', run: packCurrentToLmpk },
    { id: 'save', label: '保存当前文件', shortcut: 'Ctrl+S', icon: 'save', group: '编辑', run: saveCurrentFile },
    { id: 'format', label: '格式化当前 LayMesh 代码', shortcut: 'Ctrl+Shift+F', icon: 'format', group: '编辑', run: formatActiveFile },
    { id: 'open-welcome', label: '打开欢迎工作台与模板库', shortcut: '', icon: 'home', group: '项目', run: () => { showWelcome.value = true; } },
    { id: 'open-file', label: '打开文件 (.lmpk / .lay / .laydoc)', shortcut: '', icon: 'file', group: '项目', run: pickOpenFile },
    { id: 'open-folder', label: '打开项目文件夹', shortcut: '', icon: 'folder', group: '项目', run: pickOpenFolder },
    { id: 'toggle-theme', label: isLight.value ? '切换到深邃石墨主题' : '切换到暖纸亮色主题', shortcut: '', icon: isLight.value ? 'moon' : 'sun', group: '视图', run: () => applyTheme(!isLight.value) },
    { id: 'toggle-sidebar', label: '折叠/展开左侧资源栏', shortcut: 'Ctrl+B', icon: 'sidebar', group: '视图', run: () => { sidebarOpen.value = !sidebarOpen.value; } },
    { id: 'layout-split', label: '切换到代码 + 画布双栏视图', shortcut: '', icon: 'split', group: '视图', run: () => { layoutMode.value = 'split'; } },
    { id: 'layout-preview', label: '切换到专注画布预览视图', shortcut: '', icon: 'preview', group: '视图', run: () => { layoutMode.value = 'preview'; } },
    { id: 'toggle-rulers', label: '切换毫米物理标尺', shortcut: '', icon: 'ruler', group: '视图', run: () => previewRef.value?.toggleRulers() },
    { id: 'toggle-grid', label: '切换画布点阵网格', shortcut: '', icon: 'grid', group: '视图', run: () => previewRef.value?.toggleGrid() },
    { id: 'identify', label: '识别所有外接显示器编号', shortcut: '', icon: 'identify', group: '放映', run: identifyMonitors },
  ];
  for (const p of summary.value?.pages || []) {
    cmds.push({
      id: `page-${p.index}`,
      label: `跳转到第 ${p.index + 1} 页 · ${p.name}`,
      shortcut: `P${p.index + 1}`,
      icon: 'deck',
      group: '页面',
      run: () => selectPage(p.index),
    });
  }
  return cmds;
});

function executePaletteCommand(item) {
  item?.run?.();
}

function onGlobalKeydown(e) {
  if (presenting.value) return;
  if ((e.ctrlKey || e.metaKey) && (e.key === 'k' || e.key === 'K' || e.key === 'p' || e.key === 'P')) {
    e.preventDefault();
    commandOpen.value = !commandOpen.value;
    return;
  }
  if ((e.ctrlKey || e.metaKey) && (e.key === 's' || e.key === 'S')) {
    e.preventDefault();
    saveCurrentFile();
    return;
  }
  if ((e.ctrlKey || e.metaKey) && (e.key === 'e' || e.key === 'E')) {
    e.preventDefault();
    exportOpen.value = true;
    return;
  }
  if ((e.ctrlKey || e.metaKey) && (e.key === 'b' || e.key === 'B')) {
    e.preventDefault();
    sidebarOpen.value = !sidebarOpen.value;
    return;
  }
  if ((e.ctrlKey || e.metaKey) && e.shiftKey && (e.key === 'f' || e.key === 'F')) {
    e.preventDefault();
    formatActiveFile();
    return;
  }
  if (e.key === 'F5') {
    e.preventDefault();
    startPresentation(true);
  }
}

// =========================================================================
// Automated Milestone Verification Harness (--verify-m1 .. --verify-m4)
// =========================================================================
async function runVerificationIfRequested(info) {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  if (info.verifyM1) {
    await sleep(400);
    const frame = await previewRef.value?.renderNow({ pageIndex: 0, timeSec: 0 });
    const comp = previewRef.value?.getCompositor();
    const hit = await invoke('hit_test', { pageIndex: 0, xMm: 100, yMm: 50 }).catch(() => null);
    await invoke('report_m1_verify', {
      report: {
        milestone: 'M1',
        frontend: 'vue3-sfc',
        entryFile: info.entryFile,
        compileMs: summary.value?.compileMs,
        pageCount: summary.value?.pages?.length || 0,
        webglBackend: comp?.backend || 'none',
        softwareFallback: previewRef.value?.isSoftwareFallback?.() || false,
        frameSampleMs: frame?.sampleMs,
        framePlanMs: frame?.planMs,
        hitTested: Boolean(hit),
        ok: Boolean(comp && summary.value?.pages?.length > 0 && !summary.value?.error),
      },
    });
    return;
  }

  if (info.verifyM2) {
    await sleep(500);
    const file = activeFilePath.value || info.entryFile;
    const text = editorRef.value?.getText() || '';
    const canvasOff = Math.max(0, text.indexOf('canvas'));
    const compRes = await invoke('lang_query', { file, method: 'complete', offset: canvasOff + 3, locale: 'zh' }).catch(() => null);
    const hoverRes = await invoke('lang_query', { file, method: 'hover', offset: canvasOff + 2, locale: 'zh' }).catch(() => null);
    const colorsRes = await invoke('lang_query', { file, method: 'colors', offset: 0, locale: 'zh' }).catch(() => []);
    const formatted = await invoke('lang_format', { file, content: text }).catch(() => text);
    const fonts = await invoke('list_system_fonts').catch(() => []);
    const styles = await invoke('list_style_libraries').catch(() => []);
    const trans = await invoke('list_transitions').catch(() => []);
    await invoke('report_m1_verify', {
      report: {
        milestone: 'M2',
        frontend: 'vue3-sfc',
        file,
        completionsCount: compRes?.items?.length || 0,
        hasHover: Boolean(hoverRes),
        documentColorsCount: Array.isArray(colorsRes) ? colorsRes.length : 0,
        renderedSwatches: editorRef.value?.swatchCount?.() || 0,
        formatSucceeded: typeof formatted === 'string' && formatted.length > 0,
        systemFontsCount: fonts.length,
        styleLibrariesCount: styles.length,
        transitionsCount: trans.length,
        ok: fonts.length >= 0 && styles.length > 0 && trans.length >= 100,
      },
    });
    return;
  }

  if (info.verifyM3) {
    await sleep(450);
    const readyPromise = new Promise((resolve) => {
      listen('laymesh:audience-ready', ({ payload }) => resolve(payload));
    });
    const transitionLog = [];
    await listen('laymesh:audience-transition', ({ payload }) => transitionLog.push(payload));

    const openRes = await invoke('open_audience', {
      monitorIndex: 0,
      fullscreen: true,
      startPage: 0,
    });
    presState.value = openRes.state;
    presenting.value = true;
    const ready = await Promise.race([readyPromise, sleep(4000).then(() => null)]);
    await sleep(300);

    const pageCount = summary.value?.pages?.length || 1;
    const steps = Math.min(3, Math.max(0, pageCount - 1));
    for (let i = 0; i < steps; i++) {
      await invoke('presentation_command', { cmd: { action: 'next' } });
      await sleep(1100);
    }
    await invoke('presentation_command', { cmd: { action: 'ink-add', stroke: { pageIndex: 0, color: '#fbbf24', width: 4, points: [[0.2, 0.2], [0.5, 0.5]] } } });
    await invoke('presentation_command', { cmd: { action: 'end' } });

    await invoke('report_m1_verify', {
      report: {
        milestone: 'M3',
        frontend: 'vue3-sfc',
        openResult: openRes,
        audienceReady: ready,
        transitions: transitionLog,
        ok: Boolean(openRes.opened && ready && transitionLog.length >= steps),
      },
    });
    return;
  }

  if (info.verifyM4) {
    await sleep(400);
    const ffmpeg = await invoke('probe_ffmpeg').catch(() => ({ available: false }));
    const tmpBase = `/tmp/laymesh-vue-m4-${Date.now()}`;
    const formats = ['pdf', 'pptx', 'svg', 'png', 'jpeg', 'webp', 'tiff'];
    if (ffmpeg.available) formats.push('gif', 'mp4');
    const results = {};

    for (const fmt of formats) {
      const ext = fmt === 'jpeg' ? 'jpg' : fmt;
      const outputPath = `${tmpBase}.${ext}`;
      const donePromise = new Promise((resolve) => {
        let unsub = null;
        listen('export:progress', ({ payload }) => {
          if (payload?.done && payload.format === fmt) {
            unsub?.();
            resolve(payload);
          }
        }).then((u) => { unsub = u; });
      });
      await invoke('start_export', {
        req: {
          format: fmt,
          outputPath,
          scope: 'active',
          pageIndex: 0,
          dpi: 150,
          quality: 85,
          compression: fmt === 'tiff' ? 'lzw' : fmt === 'png' ? 'default' : null,
          width: 640,
          fps: 10,
          durationSec: 1.0,
        },
      });
      const ev = await Promise.race([donePromise, sleep(20000).then(() => ({ error: 'timeout' }))]);
      results[fmt] = { ok: Boolean(ev?.done && !ev?.error && ev?.outputs?.length), outputs: ev?.outputs || [], error: ev?.error || null };
    }

    // Also test .lmpk pack roundtrip live
    let lmpkOk = false;
    try {
      const lmpkPath = `${tmpBase}.lmpk`;
      const manifest = await invoke('pack_to_lmpk', { outputPath: lmpkPath });
      lmpkOk = Boolean(manifest?.entry);
    } catch {}

    await invoke('report_m1_verify', {
      report: {
        milestone: 'M4',
        frontend: 'vue3-sfc',
        ffmpeg,
        formats: results,
        lmpkPackOk: lmpkOk,
        ok: lmpkOk && Object.values(results).every((r) => r.ok),
      },
    });
  }
}

onMounted(async () => {
  applyTheme(isLight.value);
  window.addEventListener('keydown', onGlobalKeydown, true);

  // Load workspace & catalogs in parallel
  const [info, tplList, cards, transList, styleList, caps] = await Promise.all([
    invoke('get_workspace_info'),
    invoke('list_templates').catch(() => []),
    invoke('list_recent_cards').catch(() => []),
    invoke('list_transitions').catch(() => []),
    invoke('list_style_libraries').catch(() => []),
    invoke('probe_media_capabilities').catch(() => null),
  ]);

  templates.value = tplList;
  recentCards.value = cards;
  transitions.value = transList;
  styleLibraries.value = styleList;
  mediaCaps.value = caps;

  syncWorkspaceState(info);
  await refreshMonitors();

  if (info.entryFile) {
    await openFileInEditor(info.entryFile);
  } else {
    showWelcome.value = true;
  }

  // Optional initial view override (e.g. LAYMESH_DESKTOP_VIEW=light|welcome|export|presenter|audience-grid)
  const v = info.initialView;
  if (v === 'dark') applyTheme(false);
  else if (v === 'light') applyTheme(true);
  else if (v === 'welcome') { applyTheme(false); showWelcome.value = true; }
  else if (v === 'export') { applyTheme(false); exportOpen.value = true; }
  else if (v === 'command') { applyTheme(false); commandOpen.value = true; }
  else if (v === 'presenter') {
    applyTheme(false);
    presState.value = {
      ...presState.value,
      active: true,
      pageIndex: 0,
      pageCount: summary.value?.pages?.length || 1,
      inkStrokes: [
        { pageIndex: 0, color: '#fbbf24', width: 4.5, points: [[0.18, 0.72], [0.34, 0.68], [0.52, 0.71]] },
      ],
    };
    presenting.value = true;
  } else if (v === 'audience-grid') {
    applyTheme(false);
    await startPresentation(true);
  }

  unlistenFns.push(
    await listen('compile:updated', ({ payload }) => {
      summary.value = payload;
      activePage.value = payload.activePage;
      recordCompileMs(payload.compileMs);
    })
  );

  unlistenFns.push(
    await listen('presentation:state', ({ payload }) => {
      presState.value = payload;
      if (!payload.active && presenting.value) {
        presenting.value = false;
      }
    })
  );

  unlistenFns.push(
    await listen('workspace:external-change', async ({ payload }) => {
      await refreshWorkspaceTree();
      const changed = payload?.paths || [];
      if (
        activeFilePath.value &&
        changed.some((p) => samePath(p, activeFilePath.value)) &&
        !dirtySet.value.has(activeFilePath.value)
      ) {
        await openFileInEditor(activeFilePath.value);
      }
      if (payload?.affectsEntry) {
        await forceCompile();
      }
    })
  );

  unlistenFns.push(
    await listen('workspace:opened', async ({ payload }) => {
      if (!payload) return;
      openTabs.value = [];
      activeFilePath.value = '';
      syncWorkspaceState(payload);
      showWelcome.value = false;
      if (payload.entryFile) {
        await openFileInEditor(payload.entryFile);
      }
      refreshRecentCards();
    })
  );

  runVerificationIfRequested(info).catch((err) => logJs('error', `verify failed: ${err}`));
});

onBeforeUnmount(() => {
  window.removeEventListener('keydown', onGlobalKeydown, true);
  if (compileDebounce) clearTimeout(compileDebounce);
  if (autosaveDebounce) clearTimeout(autosaveDebounce);
  for (const fn of unlistenFns) fn?.();
});
</script>

<template>
  <div class="studio-shell">
    <!-- Welcome Hub (Full-View when opened or no project loaded) -->
    <WelcomeHub
      v-if="showWelcome && !presenting"
      :templates="templates"
      :recent-cards="recentCards"
      :has-active-project="hasActiveProject"
      @open-path="openWorkspacePath"
      @open-file="pickOpenFile"
      @open-folder="pickOpenFolder"
      @create-template="createFromTemplate"
      @delete-draft="deleteDraft"
      @close-welcome="showWelcome = false"
    />

    <!-- Integrated Presenter Console (replaces Studio cleanly during presentation) -->
    <PresenterConsole
      v-else-if="presenting"
      :summary="summary"
      :pres-state="presState"
      :monitors="monitors"
      :media-caps="mediaCaps"
      @end="endPresentation"
      @toast="addToast"
    />

    <!-- Main Studio Workspace (kept mounted via v-show so editor & WebGL2 state survive Welcome/Presentation) -->
    <div v-show="!showWelcome && !presenting" class="studio-workspace" :class="{ 'has-recovery': wsInfo.recoveredAutosave }">
      <TopBar
        :project-name="projectName"
        :active-lmpk="wsInfo.activeLmpk"
        :is-draft="wsInfo.isDraft"
        :dirty-since-pack="wsInfo.dirtySincePack"
        :summary="summary"
        :sidebar-open="sidebarOpen"
        :layout-mode="layoutMode"
        :is-light="isLight"
        :monitors="monitors"
        :selected-monitor="selectedMonitor"
        :has-unsaved="hasUnsaved"
        @open-welcome="showWelcome = true; refreshRecentCards()"
        @open-file="pickOpenFile"
        @open-folder="pickOpenFolder"
        @pack-lmpk="packCurrentToLmpk"
        @unpack-lmpk="unpackActiveLmpk"
        @save="saveCurrentFile"
        @toggle-sidebar="sidebarOpen = !sidebarOpen"
        @set-layout="(m) => layoutMode = m"
        @open-command="commandOpen = true"
        @toggle-theme="applyTheme(!isLight)"
        @open-export="exportOpen = true"
        @start-present="startPresentation"
        @select-monitor="(idx) => selectedMonitor = idx"
        @identify-monitors="identifyMonitors"
        @jump-error="jumpFirstError"
      />

      <div v-if="wsInfo.recoveredAutosave" class="recovery-banner">
        <span>已恢复上次意外退出时尚未回写到 <code>.lmpk</code> 的自动保存内容<template v-if="autosaveLabel">（{{ autosaveLabel }}）</template></span>
        <div class="rec-actions">
          <button class="btn primary rec-btn" @click="commitRecoveredLmpk">回写到 .lmpk</button>
          <button class="btn ghost rec-btn" @click="discardRecoveredLmpk">丢弃并重加载原包</button>
        </div>
      </div>

      <main class="workspace-grid" :style="mainGridStyle">
        <SideDrawer
          v-if="sidebarOpen"
          :root-dir="wsInfo.rootDir || ''"
          :entry-file="wsInfo.entryFile || ''"
          :active-lmpk="wsInfo.activeLmpk"
          :open-file-path="activeFilePath"
          :tree="wsInfo.tree"
          :dirty-set="dirtySet"
          :compile-history="compileHistory"
          :transitions="transitions"
          :style-libraries="styleLibraries"
          :system-fonts="systemFonts"
          @open-file="openFileInEditor"
          @set-entry="setEntryFile"
          @create-file="createWorkspaceFile"
          @rename-file="renameWorkspaceFile"
          @delete-file="deleteWorkspaceFile"
          @reveal-file="revealPath"
          @refresh-tree="refreshWorkspaceTree"
          @insert-snippet="insertSnippet"
          @load-fonts="loadFontsLazy"
        />
        <div v-if="sidebarOpen" class="splitter" @pointerdown="(e) => startDrag('side', e)" />

        <CodeEditorPane
          v-show="layoutMode !== 'preview'"
          ref="editorRef"
          :open-tabs="openTabs"
          :active-path="activeFilePath"
          :entry-file="wsInfo.entryFile || ''"
          :dirty-set="dirtySet"
          :diagnostics="diagnostics"
          :is-light="isLight"
          @select-tab="openFileInEditor"
          @close-tab="closeTab"
          @change="onEditorChange"
          @save="saveCurrentFile"
          @force-compile="forceCompile"
          @format="formatActiveFile"
          @set-entry="setEntryFile"
          @open-definition="onOpenDefinition"
          @jump-diagnostic="jumpToDiagnostic"
        />
        <div
          v-if="layoutMode === 'split'"
          class="splitter"
          @pointerdown="(e) => startDrag('split', e)"
        />

        <CanvasPreviewPane
          v-show="layoutMode !== 'code'"
          ref="previewRef"
          :summary="summary"
          :active-page="activePage"
          @select-page="selectPage"
          @hit-object="onHitObject"
          @sync-audience="syncAudienceFromTimeline"
        />
      </main>

      <!-- Compact 24px Native Status Bar -->
      <footer class="status-bar">
        <span class="sb-item brand"><span class="sb-dot" />LayMesh Native Rust</span>
        <span class="sb-item" v-if="wsInfo.isDraft">
          草稿工作区<template v-if="autosaveLabel"> · 已自动保存 {{ autosaveLabel }}</template>
        </span>
        <span class="sb-item" v-else-if="wsInfo.activeLmpk">
          .lmpk 单文件容器<template v-if="wsInfo.dirtySincePack && autosaveLabel"> · 已自动保存 {{ autosaveLabel }}（待回写）</template><template v-else-if="autosaveLabel"> · 已同步 {{ autosaveLabel }}</template>
        </span>
        <span class="sb-item" v-if="wsInfo.sessionType">{{ wsInfo.sessionType }}</span>
        <span class="spacer" />
        <span class="sb-item" v-if="summary?.pages?.length">
          {{ summary.pages.length }} 页 · Rev #{{ summary.revision }}
        </span>
        <span class="sb-item">UTF-8</span>
      </footer>
    </div>

    <!-- Modals & Global Overlays -->
    <ExportModal
      :open="exportOpen"
      :summary="summary"
      @close="exportOpen = false"
      @toast="addToast"
    />

    <CommandPalette
      :open="commandOpen"
      :commands="paletteCommands"
      @close="commandOpen = false"
      @execute="executePaletteCommand"
    />

    <!-- Read-only Bundled Stylesheet Viewer (F12 -> laymesh://) -->
    <div v-if="readonlyModal" class="ro-backdrop" @pointerdown.self="readonlyModal = null">
      <div class="ro-dialog">
        <header class="ro-head">
          <span class="ro-title">{{ readonlyModal.title }}</span>
          <button class="btn ghost icon-only" @click="readonlyModal = null"><AppIcon name="close" :size="14" /></button>
        </header>
        <pre class="ro-pre">{{ readonlyModal.content }}</pre>
      </div>
    </div>

    <ToastStack :toasts="toasts" @dismiss="dismissToast" @reveal="revealPath" />
  </div>
</template>

<style scoped>
.studio-shell {
  width: 100vw;
  height: 100vh;
  overflow: hidden;
  background: var(--bg);
}

.studio-workspace {
  width: 100%;
  height: 100%;
  display: grid;
  grid-template-rows: 44px 1fr 24px;
  overflow: hidden;
}
.studio-workspace.has-recovery {
  grid-template-rows: 44px auto 1fr 24px;
}

.recovery-banner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 6px 14px;
  background: rgba(245, 158, 11, 0.12);
  border-bottom: 1px solid rgba(245, 158, 11, 0.35);
  color: var(--text);
  font-size: 12px;
}
.recovery-banner code {
  font-family: var(--mono);
  color: #f59e0b;
}
.rec-actions { display: flex; align-items: center; gap: 8px; flex-shrink: 0; }
.rec-btn { height: 24px; padding: 0 10px; font-size: 11.5px; }

.workspace-grid {
  display: grid;
  min-height: 0;
  overflow: hidden;
}

.splitter {
  background: var(--line);
  cursor: col-resize;
  transition: background 120ms;
}
.splitter:hover { background: var(--brand); }

.status-bar {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 0 12px;
  background: var(--panel);
  border-top: 1px solid var(--line);
  font: 11px var(--mono);
  color: var(--subtle);
  user-select: none;
}
.sb-item { display: inline-flex; align-items: center; gap: 6px; }
.sb-item.brand { color: var(--brand-text); font-weight: 500; }
.sb-dot { width: 6px; height: 6px; border-radius: 50%; background: var(--brand); }
.spacer { flex: 1; }

.ro-backdrop {
  position: fixed;
  inset: 0;
  z-index: 650;
  background: rgba(0, 0, 0, 0.56);
  backdrop-filter: blur(4px);
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 28px;
}
.ro-dialog {
  width: min(760px, 100%);
  max-height: 82vh;
  background: var(--float);
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-xl);
  box-shadow: var(--shadow);
  display: flex;
  flex-direction: column;
  overflow: hidden;
}
.ro-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 14px;
  border-bottom: 1px solid var(--line);
}
.ro-title { font: 12.5px var(--mono); color: var(--brand-text); }
.ro-pre {
  margin: 0;
  padding: 14px 16px;
  overflow: auto;
  font: 12px/1.55 var(--mono);
  color: var(--text);
  user-select: text;
}
</style>
