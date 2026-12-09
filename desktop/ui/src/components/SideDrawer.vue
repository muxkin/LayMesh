<script setup>
import { ref, computed, onMounted, onBeforeUnmount } from 'vue';
import AppIcon from './AppIcon.vue';

const props = defineProps({
  rootDir: { type: String, default: '' },
  entryFile: { type: String, default: '' },
  activeLmpk: { type: String, default: null },
  openFilePath: { type: String, default: '' },
  tree: { type: Array, default: () => [] },
  dirtySet: { type: Object, default: () => new Set() },
  compileHistory: { type: Array, default: () => [] },
  transitions: { type: Array, default: () => [] },
  styleLibraries: { type: Array, default: () => [] },
  systemFonts: { type: Array, default: () => [] },
});

const emit = defineEmits([
  'open-file',
  'set-entry',
  'create-file',
  'rename-file',
  'delete-file',
  'reveal-file',
  'refresh-tree',
  'insert-snippet',
  'load-fonts',
]);

const activeTab = ref('files'); // 'files' | 'transitions' | 'styles' | 'fonts'
const searchQuery = ref('');
const collapsedDirs = ref(new Set());
const ctxMenu = ref(null); // { x, y, node }
const inlineDialog = ref(null); // { mode: 'create' | 'rename', value, targetNode }

const projectLabel = computed(() => {
  if (props.activeLmpk) return props.activeLmpk.split(/[\\/]/).pop();
  if (props.rootDir) return props.rootDir.split(/[\\/]/).pop();
  return '未打开工作区';
});

const flatRows = computed(() => {
  const rows = [];
  const walk = (nodes, depth) => {
    for (const n of nodes) {
      rows.push({ ...n, depth });
      if (n.isDir && !collapsedDirs.value.has(n.path) && n.children?.length) {
        walk(n.children, depth + 1);
      }
    }
  };
  walk(props.tree, 0);
  return rows;
});

const filteredTransitions = computed(() => {
  const q = searchQuery.value.trim().toLowerCase();
  const list = props.transitions;
  if (!q) return list.slice(0, 60);
  return list.filter((t) => t.name.toLowerCase().includes(q)).slice(0, 60);
});

const filteredStyles = computed(() => {
  const q = searchQuery.value.trim().toLowerCase();
  if (!q) return props.styleLibraries;
  return props.styleLibraries.filter((s) => s.name.toLowerCase().includes(q) || s.path.toLowerCase().includes(q));
});

const filteredFonts = computed(() => {
  const q = searchQuery.value.trim().toLowerCase();
  const list = props.systemFonts;
  if (!q) return list.slice(0, 80);
  return list.filter((f) => f.family.toLowerCase().includes(q) || f.style.toLowerCase().includes(q)).slice(0, 80);
});

const sparklinePoints = computed(() => {
  const vals = props.compileHistory.slice(-20);
  if (!vals.length) return '';
  const max = Math.max(20, ...vals);
  if (vals.length === 1) {
    const y = (26 - Math.min(24, (vals[0] / max) * 20)).toFixed(1);
    return `0,${y} 180,${y}`;
  }
  return vals
    .map((v, i) => {
      const x = (i / (vals.length - 1)) * 180;
      const y = 26 - Math.min(24, (v / max) * 22);
      return `${x.toFixed(1)},${y.toFixed(1)}`;
    })
    .join(' ');
});

const latestCompileMs = computed(() => {
  const vals = props.compileHistory;
  return vals.length ? `${Math.round(vals[vals.length - 1])} ms` : '--';
});

function iconFor(node) {
  if (node.isDir) return 'folder';
  if (node.ext === 'laydoc') return 'deck';
  if (node.ext === 'lay') return 'lay';
  if (node.ext === 'lcss' || node.ext === 'css') return 'style';
  return 'file';
}

function clickRow(row) {
  if (row.isDir) {
    const next = new Set(collapsedDirs.value);
    if (next.has(row.path)) next.delete(row.path);
    else next.add(row.path);
    collapsedDirs.value = next;
  } else {
    emit('open-file', row.path);
  }
}

function openContextMenu(e, row) {
  e.preventDefault();
  ctxMenu.value = {
    x: Math.min(e.clientX, window.innerWidth - 200),
    y: Math.min(e.clientY, window.innerHeight - 210),
    node: row,
  };
}

function closeContext() {
  ctxMenu.value = null;
}

function switchTab(tab) {
  activeTab.value = tab;
  searchQuery.value = '';
  if (tab === 'fonts' && !props.systemFonts.length) {
    emit('load-fonts');
  }
}

function openCreateInput(prefix = '') {
  ctxMenu.value = null;
  inlineDialog.value = { mode: 'create', value: `${prefix}new-scene.lay`, targetNode: null };
}

function openRenameInput(node) {
  ctxMenu.value = null;
  inlineDialog.value = { mode: 'rename', value: node.name, targetNode: node };
}

function submitInlineDialog() {
  if (!inlineDialog.value) return;
  const val = inlineDialog.value.value.trim();
  if (!val) { inlineDialog.value = null; return; }
  if (inlineDialog.value.mode === 'create') {
    emit('create-file', val);
  } else if (inlineDialog.value.mode === 'rename' && inlineDialog.value.targetNode) {
    emit('rename-file', { oldPath: inlineDialog.value.targetNode.path, newName: val });
  }
  inlineDialog.value = null;
}

function onDocPointerDown(e) {
  if (ctxMenu.value && !e.target.closest('.ctx-menu')) ctxMenu.value = null;
}

onMounted(() => document.addEventListener('pointerdown', onDocPointerDown));
onBeforeUnmount(() => document.removeEventListener('pointerdown', onDocPointerDown));
</script>

<template>
  <aside class="drawer">
    <!-- Tab Switcher -->
    <div class="drawer-tabs">
      <button class="dtab" :class="{ active: activeTab === 'files' }" @click="switchTab('files')">文件</button>
      <button class="dtab" :class="{ active: activeTab === 'transitions' }" @click="switchTab('transitions')">
        转场 <span class="cnt">{{ transitions.length || 125 }}</span>
      </button>
      <button class="dtab" :class="{ active: activeTab === 'styles' }" @click="switchTab('styles')">样式库</button>
      <button class="dtab" :class="{ active: activeTab === 'fonts' }" @click="switchTab('fonts')">字体</button>
    </div>

    <!-- Tab 1: Workspace Files -->
    <template v-if="activeTab === 'files'">
      <div class="ws-card">
        <div class="ws-icon"><AppIcon :name="activeLmpk ? 'package' : 'folder'" :size="16" /></div>
        <div class="ws-meta">
          <div class="ws-name">{{ projectLabel }}</div>
          <div class="ws-sub">{{ activeLmpk ? '专属工程包 (.lmpk)' : '本地工作区' }}</div>
        </div>
        <button class="btn ghost icon-only" @click="openCreateInput('')" title="新建文件">
          <AppIcon name="plus" :size="14" />
        </button>
      </div>

      <!-- Inline Create / Rename Bar (replaces browser prompt!) -->
      <form v-if="inlineDialog" class="inline-form" @submit.prevent="submitInlineDialog">
        <input
          v-model="inlineDialog.value"
          class="inline-input"
          :placeholder="inlineDialog.mode === 'create' ? '相对路径，如 slide2.lay' : '新文件名'"
          autofocus
          @keydown.esc="inlineDialog = null"
        />
        <button type="submit" class="btn primary" style="height:26px;padding:0 8px;">确定</button>
      </form>

      <div class="tree-list">
        <div v-if="!flatRows.length" class="empty-hint">暂无文件，点击右上角 ＋ 新建或打开项目</div>
        <button
          v-for="row in flatRows"
          :key="row.path"
          class="tree-row"
          :class="{ active: row.path === openFilePath, entry: row.path === entryFile }"
          :style="{ paddingLeft: `${10 + row.depth * 14}px` }"
          @click="clickRow(row)"
          @contextmenu="openContextMenu($event, row)"
          :title="row.relPath"
        >
          <AppIcon
            v-if="row.isDir"
            :name="collapsedDirs.has(row.path) ? 'chevron-right' : 'chevron-down'"
            :size="12"
            class="dir-caret"
          />
          <AppIcon :name="iconFor(row)" :size="14" class="file-ic" />
          <span class="row-name">{{ row.name }}</span>
          <span v-if="dirtySet.has(row.path)" class="dirty-dot" title="未保存" />
          <span v-if="row.path === entryFile" class="entry-tag">入口</span>
        </button>
      </div>

      <!-- Compile Activity Sparkline -->
      <div class="spark-card">
        <div class="spark-head">
          <span>编译活动</span>
          <span class="spark-val">{{ latestCompileMs }}</span>
        </div>
        <svg viewBox="0 0 180 28" class="spark-svg" preserveAspectRatio="none">
          <polyline
            v-if="sparklinePoints"
            :points="sparklinePoints"
            fill="none"
            stroke="var(--highlight)"
            stroke-width="1.6"
            stroke-linecap="round"
            stroke-linejoin="round"
          />
        </svg>
        <div class="spark-foot">
          <span>最近 {{ compileHistory.length }} 次</span>
          <span>Native Rust</span>
        </div>
      </div>
    </template>

    <!-- Tab 2: 125 GL Transitions Catalog -->
    <template v-else-if="activeTab === 'transitions'">
      <div class="search-box">
        <AppIcon name="search" :size="13" />
        <input v-model="searchQuery" placeholder="搜索 125 种转场..." />
      </div>
      <div class="asset-grid">
        <button
          v-for="tr in filteredTransitions"
          :key="tr.name"
          class="tr-card"
          @click="emit('insert-snippet', `transition(name=&quot;${tr.name}&quot;, duration=650ms)`)"
          :title="`点击插入 ${tr.name} 转场代码`"
        >
          <div class="tr-preview">
            <AppIcon name="sparkles" :size="15" />
            <span v-if="tr.hasTextures" class="tr-tex">TEX</span>
          </div>
          <div class="tr-name">{{ tr.name }}</div>
        </button>
      </div>
    </template>

    <!-- Tab 3: Built-in Style Libraries -->
    <template v-else-if="activeTab === 'styles'">
      <div class="search-box">
        <AppIcon name="search" :size="13" />
        <input v-model="searchQuery" placeholder="搜索内置样式库..." />
      </div>
      <div class="asset-list">
        <button
          v-for="lib in filteredStyles"
          :key="lib.path"
          class="lib-row"
          @click="emit('insert-snippet', `stylesheet=&quot;${lib.path}&quot;`)"
          :title="`点击插入 ${lib.path}`"
        >
          <span class="lib-badge">Aa</span>
          <div class="lib-meta">
            <div class="lib-name">{{ lib.name }}</div>
            <div class="lib-sub">{{ lib.path }} · v{{ lib.version }}</div>
          </div>
          <AppIcon name="plus" :size="13" class="lib-add" />
        </button>
      </div>
    </template>

    <!-- Tab 4: OS System Fonts -->
    <template v-else>
      <div class="search-box">
        <AppIcon name="search" :size="13" />
        <input v-model="searchQuery" placeholder="搜索本机系统字体..." />
      </div>
      <div class="asset-list">
        <div v-if="!systemFonts.length" class="empty-hint">正在扫描系统字体...</div>
        <button
          v-for="f in filteredFonts"
          :key="`${f.family}-${f.style}-${f.postscriptName}`"
          class="lib-row"
          @click="emit('insert-snippet', JSON.stringify(f.family))"
          :title="`插入字体族 &quot;${f.family}&quot;`"
        >
          <span class="lib-badge" :style="{ fontFamily: f.family }">字</span>
          <div class="lib-meta">
            <div class="lib-name">{{ f.family }}</div>
            <div class="lib-sub">{{ f.style }}</div>
          </div>
          <AppIcon name="plus" :size="13" class="lib-add" />
        </button>
      </div>
    </template>

    <!-- Custom Right-Click Context Menu -->
    <div v-if="ctxMenu" class="ctx-menu" :style="{ left: `${ctxMenu.x}px`, top: `${ctxMenu.y}px` }">
      <div class="ctx-title">{{ ctxMenu.node.name }}</div>
      <button
        class="ctx-item"
        @click="openCreateInput(ctxMenu.node.isDir ? ctxMenu.node.relPath + '/' : '')"
      >
        <AppIcon name="plus" :size="14" /><span>新建场景</span>
      </button>
      <button
        v-if="!ctxMenu.node.isDir && (ctxMenu.node.ext === 'lay' || ctxMenu.node.ext === 'laydoc')"
        class="ctx-item"
        @click="emit('set-entry', ctxMenu.node.path); closeContext()"
      >
        <AppIcon name="play" :size="13" /><span>设为编译入口</span>
      </button>
      <button class="ctx-item" @click="openRenameInput(ctxMenu.node)">
        <AppIcon name="pen" :size="14" /><span>重命名</span>
      </button>
      <button class="ctx-item" @click="emit('reveal-file', ctxMenu.node.path); closeContext()">
        <AppIcon name="folder" :size="14" /><span>在文件管理器显示</span>
      </button>
      <div class="ctx-sep" />
      <button class="ctx-item danger" @click="emit('delete-file', ctxMenu.node.path); closeContext()">
        <AppIcon name="trash" :size="14" /><span>删除</span>
      </button>
    </div>
  </aside>
</template>

<style scoped>
.drawer {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
  background: var(--panel);
  border-right: 1px solid var(--line);
  user-select: none;
}

.drawer-tabs {
  display: flex;
  align-items: center;
  gap: 2px;
  padding: 6px 8px 0;
  border-bottom: 1px solid var(--line);
}
.dtab {
  padding: 6px 8px 8px;
  font-size: 12px;
  color: var(--subtle);
  border-bottom: 2px solid transparent;
  transition: color 0.14s var(--ease), border-color 0.14s var(--ease);
  display: inline-flex;
  align-items: center;
  gap: 4px;
}
.dtab:hover { color: var(--text); }
.dtab.active { color: var(--brand-text); border-bottom-color: var(--brand); font-weight: 600; }
.cnt {
  font: 10px/1.2 var(--mono);
  padding: 1px 4px;
  border-radius: 4px;
  background: var(--brand-soft);
  color: var(--brand-text);
}

.ws-card {
  display: flex;
  align-items: center;
  gap: 9px;
  margin: 10px 10px 6px;
  padding: 8px 10px;
  border-radius: var(--radius);
  background: var(--float);
  border: 1px solid var(--line);
}
.ws-icon {
  width: 28px;
  height: 28px;
  border-radius: 7px;
  background: var(--brand-soft);
  color: var(--brand-text);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}
.ws-meta { flex: 1; min-width: 0; }
.ws-name { font-size: 12.5px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.ws-sub { font-size: 11px; color: var(--subtle); }

.inline-form {
  display: flex;
  gap: 6px;
  padding: 4px 10px 8px;
}
.inline-input {
  flex: 1;
  min-width: 0;
  height: 26px;
  padding: 0 8px;
  border-radius: 6px;
  border: 1px solid var(--brand);
  background: var(--bg);
  font-size: 12px;
}

.tree-list, .asset-list {
  flex: 1;
  min-height: 0;
  overflow: auto;
  padding: 4px 6px 8px;
}
.tree-row {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 6px;
  height: 28px;
  padding-right: 8px;
  border-radius: 6px;
  font-size: 12.5px;
  color: var(--muted);
  text-align: left;
  transition: background 0.12s var(--ease), color 0.12s var(--ease);
}
.tree-row:hover { background: var(--hover); color: var(--text); }
.tree-row.active { background: var(--brand-soft); color: var(--text); font-weight: 500; }
.dir-caret { color: var(--subtle); flex-shrink: 0; }
.file-ic { color: var(--subtle); flex-shrink: 0; }
.tree-row.active .file-ic, .tree-row.entry .file-ic { color: var(--brand-text); }
.row-name { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.dirty-dot { width: 6px; height: 6px; border-radius: 50%; background: var(--amber); flex-shrink: 0; }
.entry-tag {
  font-size: 10px;
  padding: 1px 5px;
  border-radius: 4px;
  border: 1px solid rgba(16, 164, 127, 0.35);
  color: var(--brand-text);
  background: var(--brand-soft);
}

.spark-card {
  margin: 8px 10px 10px;
  padding: 9px 10px;
  border-radius: var(--radius);
  background: var(--float);
  border: 1px solid var(--line);
}
.spark-head, .spark-foot {
  display: flex;
  justify-content: space-between;
  font-size: 11px;
  color: var(--subtle);
}
.spark-val { font-family: var(--mono); color: var(--brand-text); }
.spark-svg { width: 100%; height: 28px; margin: 4px 0; display: block; }

.search-box {
  display: flex;
  align-items: center;
  gap: 7px;
  margin: 10px 10px 6px;
  padding: 0 9px;
  height: 30px;
  border-radius: var(--radius);
  background: var(--bg);
  border: 1px solid var(--line);
  color: var(--subtle);
}
.search-box input {
  flex: 1;
  min-width: 0;
  border: 0;
  background: transparent;
  font-size: 12px;
  outline: none;
}

.asset-grid {
  flex: 1;
  min-height: 0;
  overflow: auto;
  padding: 6px 10px 12px;
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 7px;
  align-content: start;
}
.tr-card {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 8px;
  border-radius: var(--radius);
  background: var(--float);
  border: 1px solid var(--line);
  text-align: left;
  transition: border-color 0.14s var(--ease), background 0.14s var(--ease);
}
.tr-card:hover { border-color: var(--brand); background: var(--brand-soft); }
.tr-preview {
  height: 38px;
  border-radius: 5px;
  background: var(--bg);
  border: 1px solid var(--line);
  display: flex;
  align-items: center;
  justify-content: center;
  position: relative;
  color: var(--brand-text);
}
.tr-tex {
  position: absolute;
  top: 4px;
  right: 4px;
  font: 9px/1.2 var(--mono);
  padding: 1px 4px;
  border-radius: 3px;
  background: var(--brand-soft);
  color: var(--brand-text);
}
.tr-name { font: 11px/1.3 var(--mono); color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

.lib-row {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 9px;
  padding: 7px 8px;
  border-radius: var(--radius);
  text-align: left;
  transition: background 0.12s var(--ease);
}
.lib-row:hover { background: var(--hover); }
.lib-badge {
  width: 28px;
  height: 28px;
  border-radius: 6px;
  background: var(--float);
  border: 1px solid var(--line);
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 12px;
  font-weight: 600;
  color: var(--brand-text);
  flex-shrink: 0;
}
.lib-meta { flex: 1; min-width: 0; }
.lib-name { font-size: 12.5px; color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.lib-sub { font-size: 11px; color: var(--subtle); font-family: var(--mono); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.lib-add { color: var(--subtle); }
.lib-row:hover .lib-add { color: var(--brand-text); }

.empty-hint { padding: 18px 12px; font-size: 12px; color: var(--subtle); text-align: center; }

.ctx-menu {
  position: fixed;
  min-width: 192px;
  padding: 5px;
  border-radius: var(--radius-lg);
  background: var(--float);
  border: 1px solid var(--line-strong);
  box-shadow: var(--shadow);
  z-index: 500;
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.ctx-title { padding: 5px 8px 4px; font: 11px/1.3 var(--mono); color: var(--subtle); border-bottom: 1px solid var(--line); margin-bottom: 2px; }
.ctx-item {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 8px;
  border-radius: 6px;
  font-size: 12.5px;
  color: var(--text);
  text-align: left;
}
.ctx-item:hover { background: var(--hover); }
.ctx-item.danger { color: var(--danger); }
.ctx-item.danger:hover { background: var(--danger-bg); }
.ctx-sep { height: 1px; background: var(--line); margin: 3px 4px; }
</style>
