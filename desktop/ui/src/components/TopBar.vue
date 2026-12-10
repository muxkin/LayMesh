<script setup>
import { ref, onMounted, onBeforeUnmount } from 'vue';
import AppIcon from './AppIcon.vue';

const props = defineProps({
  projectName: { type: String, default: 'LayMesh' },
  activeLmpk: { type: String, default: null },
  isDraft: { type: Boolean, default: false },
  dirtySincePack: { type: Boolean, default: false },
  summary: { type: Object, default: null },
  sidebarOpen: { type: Boolean, default: true },
  layoutMode: { type: String, default: 'split' }, // 'code' | 'split' | 'preview'
  isLight: { type: Boolean, default: false },
  monitors: { type: Array, default: () => [] },
  selectedMonitor: { type: Number, default: 0 },
  hasUnsaved: { type: Boolean, default: false },
});

const emit = defineEmits([
  'open-welcome',
  'open-file',
  'open-folder',
  'pack-lmpk',
  'unpack-lmpk',
  'save',
  'toggle-sidebar',
  'set-layout',
  'open-command',
  'toggle-theme',
  'open-export',
  'start-present',
  'select-monitor',
  'identify-monitors',
  'jump-error',
]);

const projectMenuOpen = ref(false);
const presentMenuOpen = ref(false);
const topbarRef = ref(null);

function closeMenus(e) {
  if (topbarRef.value && !topbarRef.value.contains(e.target)) {
    projectMenuOpen.value = false;
    presentMenuOpen.value = false;
  }
}

onMounted(() => document.addEventListener('pointerdown', closeMenus));
onBeforeUnmount(() => document.removeEventListener('pointerdown', closeMenus));

function runAndClose(fn) {
  projectMenuOpen.value = false;
  presentMenuOpen.value = false;
  fn();
}

const activePage = () => props.summary?.pages?.[props.summary?.activePage || 0];
</script>

<template>
  <header class="topbar" ref="topbarRef">
    <!-- Left Segment: Brand, Project Menu, Layout Controls -->
    <div class="seg left">
      <div class="menu-anchor">
        <button
          class="brand-btn"
          @click="projectMenuOpen = !projectMenuOpen; presentMenuOpen = false"
          title="项目与工作区菜单"
        >
          <AppIcon name="brand" :size="22" />
          <span class="proj-name">{{ projectName }}</span>
          <span v-if="isDraft" class="draft-pill">草稿</span>
          <span v-else-if="activeLmpk" class="lmpk-pill">.lmpk</span>
          <AppIcon name="chevron-down" :size="14" class="muted-ic" />
        </button>

        <div v-if="projectMenuOpen" class="popover-menu">
          <button class="menu-item" @click="runAndClose(() => emit('open-welcome'))">
            <AppIcon name="home" :size="15" /><span>欢迎工作台与模板</span>
          </button>
          <div class="menu-sep" />
          <button class="menu-item" @click="runAndClose(() => emit('open-file'))">
            <AppIcon name="file" :size="15" /><span>打开文件 (.lmpk / .lay / .laydoc)</span>
          </button>
          <button class="menu-item" @click="runAndClose(() => emit('open-folder'))">
            <AppIcon name="folder" :size="15" /><span>打开项目文件夹</span>
          </button>
          <div class="menu-sep" />
          <button class="menu-item" @click="runAndClose(() => emit('pack-lmpk'))">
            <AppIcon name="package" :size="15" /><span>打包为专属单文件 (.lmpk)</span>
          </button>
          <button v-if="activeLmpk" class="menu-item" @click="runAndClose(() => emit('unpack-lmpk'))">
            <AppIcon name="folder" :size="15" /><span>解包 .lmpk 到普通文件夹</span>
          </button>
        </div>
      </div>

      <span class="sep" />

      <button
        class="btn ghost icon-only"
        :class="{ active: sidebarOpen }"
        @click="emit('toggle-sidebar')"
        title="折叠/展开左侧边栏 (Ctrl+B)"
      >
        <AppIcon name="sidebar" :size="15" />
      </button>

      <div class="seg-group" role="group" aria-label="视图布局">
        <button
          class="seg-btn"
          :class="{ active: layoutMode === 'code' }"
          @click="emit('set-layout', 'code')"
          title="仅代码"
        >
          <AppIcon name="code" :size="14" />
        </button>
        <button
          class="seg-btn"
          :class="{ active: layoutMode === 'split' }"
          @click="emit('set-layout', 'split')"
          title="左右分栏"
        >
          <AppIcon name="split" :size="14" />
        </button>
        <button
          class="seg-btn"
          :class="{ active: layoutMode === 'preview' }"
          @click="emit('set-layout', 'preview')"
          title="仅预览"
        >
          <AppIcon name="preview" :size="14" />
        </button>
      </div>
    </div>

    <!-- Center Segment: Compile Status Capsule -->
    <div class="seg center">
      <button
        v-if="summary"
        class="status-pill"
        :class="{ error: Boolean(summary.error) }"
        @click="summary.error ? emit('jump-error') : null"
        :title="summary.error ? summary.error.message : '编译状态正常'"
      >
        <span class="pill-doc">{{ summary.docName || '未命名' }}</span>
        <span class="dot" :class="summary.error ? 'err' : summary.warnings?.length ? 'warn' : 'ok'" />
        <span class="pill-meta">
          <template v-if="summary.error">编译错误 · 点击定位</template>
          <template v-else>已编译 {{ Math.round(summary.compileMs || 0) }}ms</template>
        </span>
        <template v-if="activePage()">
          <span class="pill-sep">·</span>
          <span class="pill-dim">{{ activePage().width.toFixed(0) }}×{{ activePage().height.toFixed(0) }} mm</span>
        </template>
      </button>
    </div>

    <!-- Right Segment: Command Palette, Theme, Export, Split Present Button -->
    <div class="seg right">
      <button class="cmd-pill" @click="emit('open-command')" title="命令面板 (Ctrl+K)">
        <AppIcon name="search" :size="13" />
        <span class="kbd">Ctrl K</span>
      </button>

      <button
        v-if="hasUnsaved || isDraft || dirtySincePack"
        class="btn ghost"
        @click="emit('save')"
        :title="isDraft ? '保存草稿为 .lmpk (Ctrl+S)' : dirtySincePack ? '将自动保存回写到 .lmpk (Ctrl+S)' : '保存当前更改 (Ctrl+S)'"
      >
        <AppIcon name="save" :size="14" />
        <span>{{ isDraft ? '保存为 .lmpk' : dirtySincePack ? '回写 .lmpk' : '保存' }}</span>
      </button>

      <button
        class="btn ghost icon-only"
        @click="emit('toggle-theme')"
        :title="isLight ? '切换深色石墨主题' : '切换浅色纸白主题'"
      >
        <AppIcon :name="isLight ? 'moon' : 'sun'" :size="15" />
      </button>

      <button class="btn" @click="emit('open-export')" title="打开导出中心 (Ctrl+E)">
        <AppIcon name="export" :size="14" />
        <span>导出</span>
      </button>

      <div class="menu-anchor">
        <div class="split-present">
          <button class="btn primary split-main" @click="emit('start-present', { fullscreen: true })" title="开始双屏演讲 (F5)">
            <AppIcon name="play" :size="13" />
            <span>开始演讲</span>
          </button>
          <button
            class="btn primary split-caret"
            @click="presentMenuOpen = !presentMenuOpen; projectMenuOpen = false"
            title="选择目标屏幕或识别屏幕"
          >
            <AppIcon name="chevron-down" :size="13" />
          </button>
        </div>

        <div v-if="presentMenuOpen" class="popover-menu right-align">
          <div class="menu-heading">观众全屏目标显示器</div>
          <button
            v-for="m in monitors"
            :key="m.index"
            class="menu-item"
            :class="{ checked: selectedMonitor === m.index }"
            @click="emit('select-monitor', m.index)"
          >
            <AppIcon name="monitor" :size="14" />
            <span>屏 {{ m.index + 1 }} · {{ m.name }} ({{ m.width }}×{{ m.height }})</span>
            <AppIcon v-if="selectedMonitor === m.index" name="check" :size="14" class="check-ic" />
          </button>
          <div class="menu-sep" />
          <button class="menu-item" @click="runAndClose(() => emit('identify-monitors'))">
            <AppIcon name="identify" :size="14" /><span>识别屏幕（显示编号浮层）</span>
          </button>
          <button class="menu-item" @click="runAndClose(() => emit('start-present', { fullscreen: false }))">
            <AppIcon name="deck" :size="14" /><span>窗口化预演（不占用全屏）</span>
          </button>
        </div>
      </div>
    </div>
  </header>
</template>

<style scoped>
.topbar {
  height: 42px;
  display: grid;
  grid-template-columns: 1fr auto 1fr;
  align-items: center;
  gap: 8px;
  padding: 0 12px;
  background: var(--panel);
  border-bottom: 1px solid var(--line);
  user-select: none;
  z-index: 30;
}
.seg { display: flex; align-items: center; gap: 7px; min-width: 0; }
.seg.center { justify-content: center; }
.seg.right { justify-content: flex-end; }
.sep { width: 1px; height: 18px; background: var(--line); }

.brand-btn {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  height: 30px;
  padding: 0 8px 0 4px;
  border-radius: var(--radius);
  font-weight: 600;
  color: var(--text);
  transition: background 0.14s var(--ease);
}
.brand-btn:hover { background: var(--hover); }
.proj-name { max-width: 160px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.lmpk-pill {
  font: 10.5px/1.2 var(--mono);
  padding: 2px 5px;
  border-radius: 4px;
  background: var(--brand-soft);
  color: var(--brand-text);
  border: 1px solid rgba(16, 164, 127, 0.25);
}
.draft-pill {
  font: 10.5px/1.2 var(--mono);
  padding: 2px 6px;
  border-radius: 4px;
  background: rgba(245, 158, 11, 0.16);
  color: #f59e0b;
  border: 1px solid rgba(245, 158, 11, 0.35);
}
.muted-ic { color: var(--subtle); }

.seg-group {
  display: inline-flex;
  padding: 2px;
  border-radius: var(--radius);
  background: var(--bg);
  border: 1px solid var(--line);
}
.seg-btn {
  width: 26px;
  height: 22px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: 5px;
  color: var(--subtle);
  transition: all 0.14s var(--ease);
}
.seg-btn:hover { color: var(--text); }
.seg-btn.active { background: var(--float); color: var(--brand-text); box-shadow: 0 1px 3px rgba(0, 0, 0, 0.2); }

.status-pill {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  height: 28px;
  padding: 0 12px;
  border-radius: 99px;
  background: var(--bg);
  border: 1px solid var(--line);
  font-size: 12px;
  color: var(--muted);
  max-width: 440px;
  transition: border-color 0.14s var(--ease);
}
.status-pill:hover { border-color: var(--line-strong); }
.status-pill.error { border-color: rgba(239, 111, 108, 0.45); color: var(--danger); }
.pill-doc { color: var(--text); font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; max-width: 170px; }
.pill-meta, .pill-dim { font-family: var(--mono); font-size: 11px; white-space: nowrap; }
.pill-sep { opacity: 0.45; }
.dot { width: 7px; height: 7px; border-radius: 50%; flex-shrink: 0; }
.dot.ok { background: var(--highlight); box-shadow: 0 0 8px rgba(52, 211, 153, 0.6); }
.dot.warn { background: var(--amber); }
.dot.err { background: var(--danger); }

.cmd-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 28px;
  padding: 0 8px;
  border-radius: var(--radius);
  background: var(--bg);
  border: 1px solid var(--line);
  color: var(--subtle);
}
.cmd-pill:hover { border-color: var(--line-strong); color: var(--text); }

.split-present { display: inline-flex; }
.split-main { border-top-right-radius: 0; border-bottom-right-radius: 0; padding: 0 11px; }
.split-caret {
  border-top-left-radius: 0;
  border-bottom-left-radius: 0;
  border-left: 1px solid rgba(255, 255, 255, 0.22);
  width: 26px;
  padding: 0;
}

.menu-anchor { position: relative; }
.popover-menu {
  position: absolute;
  top: calc(100% + 6px);
  left: 0;
  min-width: 248px;
  padding: 5px;
  border-radius: var(--radius-lg);
  background: var(--float);
  border: 1px solid var(--line-strong);
  box-shadow: var(--shadow);
  z-index: 200;
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.popover-menu.right-align { left: auto; right: 0; }
.menu-heading {
  padding: 5px 8px 4px;
  font-size: 11px;
  font-weight: 600;
  color: var(--subtle);
  letter-spacing: 0.03em;
}
.menu-item {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 7px 9px;
  border-radius: 6px;
  font-size: 12.5px;
  color: var(--text);
  text-align: left;
  transition: background 0.12s var(--ease);
}
.menu-item:hover { background: var(--hover); }
.menu-item.checked { color: var(--brand-text); background: var(--brand-soft); }
.check-ic { margin-left: auto; color: var(--brand); }
.menu-sep { height: 1px; background: var(--line); margin: 4px 4px; }
</style>
