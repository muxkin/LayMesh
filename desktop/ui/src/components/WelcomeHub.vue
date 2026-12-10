<script setup>
import { ref, computed } from 'vue';
import AppIcon from './AppIcon.vue';

const props = defineProps({
  templates: { type: Array, default: () => [] },
  recentCards: { type: Array, default: () => [] },
  hasActiveProject: { type: Boolean, default: false },
});

const emit = defineEmits([
  'open-path',
  'open-file',
  'open-folder',
  'create-template',
  'delete-draft',
  'close-welcome',
]);

const nav = ref('templates'); // 'templates' | 'recent'
const search = ref('');

const filteredTemplates = computed(() => {
  const q = search.value.trim().toLowerCase();
  if (!q) return props.templates;
  return props.templates.filter(
    (t) => t.title.toLowerCase().includes(q) || t.description.toLowerCase().includes(q) || t.badge.toLowerCase().includes(q)
  );
});

const filteredRecent = computed(() => {
  const q = search.value.trim().toLowerCase();
  if (!q) return props.recentCards;
  return props.recentCards.filter((r) => r.name.toLowerCase().includes(q) || r.path.toLowerCase().includes(q));
});

function fmtTime(unix) {
  if (!unix) return '本地';
  const diff = Math.max(0, Math.floor(Date.now() / 1000) - unix);
  if (diff < 60) return '刚刚';
  if (diff < 3600) return `${Math.floor(diff / 60)} 分钟前`;
  if (diff < 86400) return `${Math.floor(diff / 3600)} 小时前`;
  const d = new Date(unix * 1000);
  return `${d.getMonth() + 1}月${d.getDate()}日`;
}
</script>

<template>
  <div class="welcome-root">
    <!-- Top Header -->
    <header class="wh-top">
      <div class="wh-brand">
        <AppIcon name="brand" :size="24" />
        <strong>LayMesh</strong>
        <span class="wh-sep">|</span>
        <span class="wh-sub">Desktop</span>
      </div>
      <div class="wh-actions">
        <button v-if="hasActiveProject" class="btn" @click="emit('close-welcome')">返回当前工作区</button>
      </div>
    </header>

    <div class="wh-body">
      <!-- Left Nav -->
      <aside class="wh-nav">
        <div class="wh-ws-badge">
          <div class="wh-monogram">Lm</div>
          <div>
            <div class="wh-ws-title">个人工作区</div>
            <div class="wh-ws-sub">Native Rust · Tauri v2</div>
          </div>
        </div>

        <div class="nav-group-label">工作区</div>
        <button class="nav-item" :class="{ active: nav === 'templates' }" @click="nav = 'templates'">
          <AppIcon name="grid" :size="15" /><span>新建模板</span><span class="nav-cnt">{{ templates.length }}</span>
        </button>
        <button class="nav-item" :class="{ active: nav === 'recent' }" @click="nav = 'recent'">
          <AppIcon name="home" :size="15" /><span>最近项目</span><span class="nav-cnt">{{ recentCards.length }}</span>
        </button>

        <div class="nav-group-label" style="margin-top:16px;">快捷打开</div>
        <button class="nav-item" @click="emit('open-file')">
          <AppIcon name="package" :size="15" /><span>打开 .lmpk / .lay / .laydoc</span>
        </button>
        <button class="nav-item" @click="emit('open-folder')">
          <AppIcon name="folder" :size="15" /><span>打开项目文件夹</span>
        </button>

        <div class="wh-nav-foot">
          <span class="live-dot" />
          <span>本地渲染引擎就绪</span>
          <span class="mono-tag">NATIVE</span>
        </div>
      </aside>

      <!-- Main Content -->
      <main class="wh-main">
        <div class="wh-hero">
          <div>
            <h1>欢迎工作台</h1>
            <p class="wh-lead">点击任意模板即刻开始创作（自动保存到草稿区），或打开 `.lmpk` 工程包与本地源码</p>
          </div>
          <div class="wh-hero-right">
            <div class="wh-search">
              <AppIcon name="search" :size="14" />
              <input v-model="search" placeholder="搜索模板或项目..." />
            </div>
          </div>
        </div>

        <!-- 6 Official Templates Grid -->
        <section v-if="nav === 'templates'" class="wh-sec">
          <div class="sec-head">
            <h2>官方模板 <span class="sec-cnt">{{ String(filteredTemplates.length).padStart(2, '0') }}</span></h2>
            <span class="sec-note">内置矢量模板库 · 毫米精确排版</span>
          </div>

          <div class="tpl-grid">
            <button
              v-for="t in filteredTemplates"
              :key="t.id"
              class="tpl-card"
              @click="emit('create-template', { template: t })"
            >
              <!-- Crisp Vector Cover Thumbnail per template -->
              <div class="tpl-cover" :class="`cover-${t.id}`">
                <svg v-if="t.id === 'nature-figure'" viewBox="0 0 320 140" class="cover-svg">
                  <rect width="320" height="140" fill="#f6f4eb" />
                  <text x="16" y="24" fill="#0f766e" font-size="8" font-family="monospace">FIG. 01 / SPECTROSCOPY</text>
                  <text x="16" y="48" fill="#163b33" font-size="18" font-weight="700" font-family="Georgia,serif">Spectral</text>
                  <text x="16" y="68" fill="#163b33" font-size="18" font-weight="700" font-family="Georgia,serif">response.</text>
                  <line x1="128" y1="112" x2="300" y2="112" stroke="#9fb0a8" stroke-width="1" />
                  <line x1="128" y1="26" x2="128" y2="112" stroke="#9fb0a8" stroke-width="1" />
                  <path d="M130 108 C165 104, 175 64, 198 76 C220 88, 232 34, 248 48 C264 62, 274 96, 298 106" fill="none" stroke="#10a47f" stroke-width="2.4" />
                  <path d="M130 110 C170 108, 192 80, 214 66 C236 52, 250 78, 298 108" fill="none" stroke="#d4ab73" stroke-width="2" />
                </svg>

                <svg v-else-if="t.id === 'research-plate'" viewBox="0 0 320 140" class="cover-svg">
                  <rect width="320" height="140" fill="#edf2ee" />
                  <text x="16" y="24" fill="#0f766e" font-size="8" font-family="monospace">RESEARCH PLATE</text>
                  <text x="16" y="48" fill="#163b33" font-size="18" font-weight="700" font-family="Georgia,serif">Phase</text>
                  <text x="16" y="68" fill="#163b33" font-size="18" font-weight="700" font-family="Georgia,serif">atlas.</text>
                  <rect x="122" y="18" width="88" height="48" rx="4" fill="#fff" stroke="#d1dcd5" />
                  <path d="M130 56 Q160 44 202 32" fill="none" stroke="#10a47f" stroke-width="2" />
                  <rect x="218" y="18" width="88" height="48" rx="4" fill="#fff" stroke="#d1dcd5" />
                  <rect x="228" y="28" width="68" height="28" fill="#10a47f" opacity="0.28" />
                  <rect x="242" y="34" width="38" height="16" fill="#d4ab73" opacity="0.7" />
                  <rect x="122" y="74" width="88" height="48" rx="4" fill="#fff" stroke="#d1dcd5" />
                  <circle cx="144" cy="108" r="2.2" fill="#10a47f" /><circle cx="158" cy="100" r="2.2" fill="#d4ab73" /><circle cx="176" cy="92" r="2.2" fill="#10a47f" /><circle cx="192" cy="86" r="2.2" fill="#163b33" />
                  <rect x="218" y="74" width="88" height="48" rx="4" fill="#fff" stroke="#d1dcd5" />
                  <rect x="228" y="96" width="8" height="18" fill="#10a47f" /><rect x="242" y="88" width="8" height="26" fill="#10a47f" /><rect x="256" y="92" width="8" height="22" fill="#34d399" /><rect x="270" y="84" width="8" height="30" fill="#163b33" /><rect x="284" y="98" width="8" height="16" fill="#d4ab73" />
                </svg>

                <svg v-else-if="t.id === 'academic-deck'" viewBox="0 0 320 140" class="cover-svg">
                  <rect width="320" height="140" fill="#102925" />
                  <text x="18" y="26" fill="#66dbb4" font-size="8" font-family="monospace">FIELD STUDIES / 2026</text>
                  <text x="18" y="54" fill="#f6f4eb" font-size="22" font-weight="700" font-family="Georgia,serif">Field</text>
                  <text x="18" y="78" fill="#f6f4eb" font-size="22" font-weight="700" font-family="Georgia,serif">Atlas.</text>
                  <path d="M140 94 Q200 32 302 74 Q236 118 140 94 Z" fill="none" stroke="#34d399" stroke-width="1.2" opacity="0.65" />
                  <path d="M156 88 Q208 42 292 74" fill="none" stroke="#bfffe9" stroke-width="1.1" opacity="0.55" />
                  <path d="M172 82 Q216 52 282 74" fill="none" stroke="#34d399" stroke-width="1.1" opacity="0.55" />
                </svg>

                <svg v-else-if="t.id === 'live-dashboard'" viewBox="0 0 320 140" class="cover-svg">
                  <rect width="320" height="140" fill="#141a20" />
                  <text x="16" y="24" fill="#7c8996" font-size="8" font-family="monospace">LIVE MEASUREMENT</text>
                  <text x="16" y="64" fill="#e8ecef" font-size="24" font-weight="700" font-family="monospace">0.842</text>
                  <path d="M110 84 L126 56 L142 92 L158 64 L174 88 L190 58 L206 86 L222 68" fill="none" stroke="#34d399" stroke-width="2" />
                  <rect x="242" y="72" width="6" height="32" fill="#d4ab73" /><rect x="252" y="56" width="6" height="48" fill="#e6b675" /><rect x="262" y="46" width="6" height="58" fill="#34d399" /><rect x="272" y="60" width="6" height="44" fill="#d4ab73" /><rect x="282" y="76" width="6" height="28" fill="#64748b" />
                </svg>

                <svg v-else-if="t.id === 'vector-poster'" viewBox="0 0 320 140" class="cover-svg">
                  <rect width="320" height="140" fill="#dfc7ad" />
                  <text x="18" y="26" fill="#5f4a37" font-size="8" font-family="monospace">VECTOR STUDIES / A4</text>
                  <text x="18" y="60" fill="#231c15" font-size="22" font-weight="700" font-family="Georgia,serif">Form</text>
                  <text x="18" y="84" fill="#231c15" font-size="22" font-weight="700" font-family="Georgia,serif">&amp; Field</text>
                  <ellipse cx="228" cy="70" rx="58" ry="34" fill="none" stroke="#3d2c1e" stroke-width="1.3" transform="rotate(-14 228 70)" />
                  <ellipse cx="228" cy="70" rx="44" ry="24" fill="none" stroke="#10a47f" stroke-width="1.4" transform="rotate(-14 228 70)" />
                  <ellipse cx="228" cy="70" rx="28" ry="14" fill="none" stroke="#3d2c1e" stroke-width="1.2" transform="rotate(-14 228 70)" />
                </svg>

                <svg v-else viewBox="0 0 320 140" class="cover-svg">
                  <rect width="320" height="140" fill="#f3f1e8" />
                  <text x="18" y="26" fill="#6c7a74" font-size="8" font-family="monospace">METRIC SERIES</text>
                  <text x="18" y="56" fill="#163b33" font-size="18" font-weight="700" font-family="Georgia,serif">Millimetre</text>
                  <text x="18" y="76" fill="#163b33" font-size="18" font-weight="700" font-family="Georgia,serif">canvas.</text>
                  <rect x="166" y="26" width="122" height="86" fill="none" stroke="#64748b" stroke-dasharray="4 3" />
                  <text x="218" y="72" fill="#64748b" font-size="11" font-family="monospace">160×90</text>
                </svg>
              </div>

              <div class="tpl-foot">
                <div>
                  <div class="tpl-title">{{ t.title }}</div>
                  <div class="tpl-dim">{{ t.dimensions }}</div>
                </div>
                <span class="tpl-badge">{{ t.badge }}</span>
              </div>
            </button>
          </div>
        </section>

        <!-- Recent Projects Table -->
        <section class="wh-sec">
          <div class="sec-head">
            <h2>最近项目</h2>
            <span class="sec-note">按修改时间 · 支持 .lmpk 实时封面</span>
          </div>

          <div v-if="!filteredRecent.length" class="empty-recent">
            暂无最近项目，点击上方任意模板即可立刻开始创作。
          </div>
          <div v-else class="recent-table">
            <div
              v-for="item in filteredRecent"
              :key="item.path"
              class="recent-row"
              role="button"
              tabindex="0"
              @click="emit('open-path', item.path)"
              @keydown.enter="emit('open-path', item.path)"
            >
              <div class="recent-thumb">
                <img v-if="item.previewDataUrl" :src="item.previewDataUrl" :alt="item.name" />
                <AppIcon v-else :name="item.isDraft ? 'sparkles' : item.path.endsWith('.lmpk') ? 'package' : item.path.endsWith('.laydoc') ? 'deck' : 'lay'" :size="16" />
              </div>
              <div class="recent-name-col">
                <div class="recent-name">
                  <span>{{ item.name }}</span>
                  <span v-if="item.isDraft" class="draft-pill">草稿</span>
                </div>
                <div class="recent-path">{{ item.isDraft ? '持久化草稿工作区 · 自动保存' : item.path }}</div>
              </div>
              <span class="recent-kind">{{ item.kind }}</span>
              <span class="recent-dim">{{ item.dimensions }}</span>
              <span class="recent-time">{{ fmtTime(item.updatedUnix) }}</span>
              <button
                v-if="item.isDraft"
                class="draft-del"
                title="删除此草稿"
                @click.stop="emit('delete-draft', item.path)"
              >
                <AppIcon name="close" :size="13" />
              </button>
              <AppIcon v-else name="chevron-right" :size="14" class="recent-arrow" />
            </div>
          </div>
        </section>
      </main>
    </div>
  </div>
</template>

<style scoped>
.welcome-root {
  position: fixed;
  inset: 0;
  z-index: 400;
  background: var(--bg);
  color: var(--text);
  display: grid;
  grid-template-rows: 46px 1fr;
}

.wh-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 18px;
  background: var(--panel);
  border-bottom: 1px solid var(--line);
}
.wh-brand { display: flex; align-items: center; gap: 9px; font-size: 14px; }
.wh-sep { color: var(--line-strong); }
.wh-sub { color: var(--subtle); font-weight: 400; }

.wh-body {
  display: grid;
  grid-template-columns: 224px 1fr;
  min-height: 0;
}

.wh-nav {
  background: var(--panel);
  border-right: 1px solid var(--line);
  padding: 14px 10px;
  display: flex;
  flex-direction: column;
  gap: 3px;
}
.wh-ws-badge {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 10px;
  margin-bottom: 12px;
  border-radius: var(--radius);
  background: var(--float);
  border: 1px solid var(--line);
}
.wh-monogram {
  width: 32px;
  height: 32px;
  border-radius: 8px;
  background: var(--brand-soft);
  color: var(--brand-text);
  font: 700 14px/32px var(--serif);
  text-align: center;
}
.wh-ws-title { font-size: 13px; font-weight: 600; }
.wh-ws-sub { font-size: 11px; color: var(--subtle); }
.nav-group-label { padding: 6px 10px 4px; font-size: 11px; color: var(--subtle); font-weight: 600; }
.nav-item {
  display: flex;
  align-items: center;
  gap: 9px;
  height: 34px;
  padding: 0 10px;
  border-radius: var(--radius);
  font-size: 12.5px;
  color: var(--muted);
  text-align: left;
  transition: all 0.14s var(--ease);
}
.nav-item:hover { background: var(--hover); color: var(--text); }
.nav-item.active { background: var(--brand-soft); color: var(--brand-text); font-weight: 500; }
.nav-cnt { margin-left: auto; font: 11px/1 var(--mono); opacity: 0.75; }
.wh-nav-foot {
  margin-top: auto;
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 10px 10px 2px;
  border-top: 1px solid var(--line);
  font-size: 11.5px;
  color: var(--subtle);
}
.live-dot { width: 6px; height: 6px; border-radius: 50%; background: var(--highlight); }
.mono-tag { margin-left: auto; font: 10px/1 var(--mono); opacity: 0.75; }

.wh-main {
  overflow: auto;
  padding: 26px 34px 32px;
  display: flex;
  flex-direction: column;
  gap: 24px;
}

.wh-hero {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 16px;
}
.wh-hero h1 { font-size: 26px; font-weight: 700; letter-spacing: -0.02em; }
.wh-lead { margin-top: 4px; color: var(--subtle); font-size: 13px; }
.wh-hero-right { display: flex; align-items: center; gap: 12px; }
.wh-search {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 34px;
  width: 240px;
  padding: 0 10px;
  border-radius: var(--radius);
  background: var(--panel);
  border: 1px solid var(--line);
  color: var(--subtle);
}
.wh-search input { flex: 1; border: 0; background: transparent; outline: none; font-size: 12.5px; }
.lmpk-toggle {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 34px;
  padding: 0 11px;
  border-radius: var(--radius);
  background: var(--panel);
  border: 1px solid var(--line);
  font-size: 12px;
  color: var(--muted);
  cursor: pointer;
}
.lmpk-toggle input { accent-color: var(--brand); }
.lmpk-toggle code { font-family: var(--mono); color: var(--brand-text); }

.wh-sec { display: flex; flex-direction: column; gap: 12px; }
.sec-head { display: flex; align-items: baseline; justify-content: space-between; }
.sec-head h2 { font-size: 14px; font-weight: 600; display: inline-flex; align-items: center; gap: 8px; }
.sec-cnt { font: 11px/1 var(--mono); padding: 2px 6px; border-radius: 5px; background: var(--float); border: 1px solid var(--line); color: var(--subtle); }
.sec-note { font-size: 12px; color: var(--subtle); }

.tpl-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 14px;
}
.tpl-card {
  display: flex;
  flex-direction: column;
  border-radius: var(--radius-lg);
  overflow: hidden;
  background: var(--panel);
  border: 1px solid var(--line);
  text-align: left;
  transition: transform 0.16s var(--ease), border-color 0.16s var(--ease), box-shadow 0.16s var(--ease);
}
.tpl-card:hover {
  transform: translateY(-2px);
  border-color: var(--brand);
  box-shadow: 0 12px 30px rgba(0, 0, 0, 0.25);
}
.tpl-cover { width: 100%; aspect-ratio: 320 / 140; overflow: hidden; border-bottom: 1px solid var(--line); }
.cover-svg { width: 100%; height: 100%; display: block; }
.tpl-foot {
  padding: 10px 12px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}
.tpl-title { font-size: 13px; font-weight: 600; color: var(--text); }
.tpl-dim { font: 11px/1.3 var(--mono); color: var(--subtle); margin-top: 2px; }
.tpl-badge {
  font: 10px/1.2 var(--mono);
  padding: 3px 6px;
  border-radius: 5px;
  background: var(--float);
  border: 1px solid var(--line);
  color: var(--brand-text);
}

.recent-table {
  border-radius: var(--radius-lg);
  border: 1px solid var(--line);
  background: var(--panel);
  overflow: hidden;
}
.recent-row {
  width: 100%;
  display: grid;
  grid-template-columns: 56px 1fr 165px 115px 76px 24px;
  align-items: center;
  gap: 12px;
  padding: 10px 14px;
  border-bottom: 1px solid var(--line);
  text-align: left;
  cursor: pointer;
  transition: background 0.12s var(--ease);
}
.recent-row:last-child { border-bottom: 0; }
.recent-row:hover { background: var(--hover); }
.recent-thumb {
  width: 56px;
  height: 34px;
  border-radius: 5px;
  overflow: hidden;
  background: var(--float);
  border: 1px solid var(--line);
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--brand-text);
}
.recent-thumb img { width: 100%; height: 100%; object-fit: cover; display: block; }
.recent-name-col { min-width: 0; }
.recent-name {
  display: flex;
  align-items: center;
  gap: 7px;
  font-size: 13px;
  font-weight: 600;
  color: var(--text);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.draft-pill {
  font: 10px/1.2 var(--mono);
  padding: 1px 6px;
  border-radius: 4px;
  background: rgba(245, 158, 11, 0.16);
  color: #f59e0b;
  border: 1px solid rgba(245, 158, 11, 0.35);
  flex-shrink: 0;
}
.draft-del {
  width: 22px;
  height: 22px;
  border-radius: 5px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: var(--subtle);
  opacity: 0.65;
  transition: all 0.12s var(--ease);
}
.draft-del:hover { opacity: 1; background: rgba(239, 68, 68, 0.18); color: #f87171; }
.recent-path { font: 11px/1.3 var(--mono); color: var(--subtle); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.recent-kind, .recent-dim, .recent-time { font-size: 12px; color: var(--muted); white-space: nowrap; }
.recent-dim { font-family: var(--mono); font-size: 11.5px; }
.recent-arrow { color: var(--subtle); }
.empty-recent { padding: 24px; text-align: center; color: var(--subtle); border: 1px dashed var(--line-strong); border-radius: var(--radius-lg); }
</style>
