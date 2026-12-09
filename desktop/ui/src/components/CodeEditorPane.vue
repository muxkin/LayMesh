<script setup>
import { ref, computed, watch, onMounted, onBeforeUnmount } from 'vue';
import AppIcon from './AppIcon.vue';
import { invoke, normalizePath, samePath } from '../lib/ipc.js';
import { loadCm6 } from '../lib/runtime-staged.js';

const props = defineProps({
  openTabs: { type: Array, default: () => [] }, // [{ path, name }]
  activePath: { type: String, default: '' },
  entryFile: { type: String, default: '' },
  dirtySet: { type: Object, default: () => new Set() },
  diagnostics: { type: Array, default: () => [] },
  isLight: { type: Boolean, default: false },
});

const emit = defineEmits([
  'select-tab',
  'close-tab',
  'change',
  'save',
  'force-compile',
  'format',
  'set-entry',
  'open-definition',
  'jump-diagnostic',
]);

const editorHostRef = ref(null);
const wrapping = ref(true);
const cursorPos = ref({ line: 1, col: 1 });

let cm6 = null;
let view = null;
let themeComp = null;
let wrapComp = null;
let signatureEffect = null;
let signatureField = null;
let layLanguage = null;
let darkTheme = null;
let lightTheme = null;
let darkHighlight = null;
let lightHighlight = null;
let composing = false;
let suppressNext = false;
let currentDocPath = '';

const canBeEntry = computed(() =>
  props.activePath && /\.(lay|laydoc)$/i.test(props.activePath) && props.activePath !== props.entryFile
);

const shortRel = computed(() => {
  if (!props.activePath) return '';
  return props.activePath.split(/[\\/]/).slice(-2).join(' › ');
});

async function nativeLangQuery(file, method, offset = 0, params = {}) {
  try {
    if (method === 'colorPresentations') {
      return await invoke('lang_color_presentations', {
        file,
        from: params.from,
        to: params.to,
        rgba: params.rgba,
      });
    }
    if (currentDocPath === file && view) {
      await invoke('update_buffer', {
        path: file,
        content: view.state.doc.toString(),
        recompile: false,
      }).catch(() => {});
    }
    return await invoke('lang_query', { file, method, offset, locale: 'zh' });
  } catch {
    return undefined;
  }
}

function initStaticCm6(m) {
  cm6 = m;
  themeComp = new m.Compartment();
  wrapComp = new m.Compartment();
  signatureEffect = m.StateEffect.define();
  signatureField = m.StateField.define({
    create: () => null,
    update(val, tr) {
      for (const eff of tr.effects) if (eff.is(signatureEffect)) return eff.value;
      return tr.docChanged || tr.selection ? null : val;
    },
    provide: (f) => m.showTooltip.from(f),
  });

  layLanguage = m.StreamLanguage.define({
    startState: () => ({ quote: null, raw: false, math: false, css: 0, comment: false }),
    token(s, state) {
      if (state.comment) {
        if (s.skipTo('*/')) { s.match('*/'); state.comment = false; } else s.skipToEnd();
        return 'comment';
      }
      if (state.quote) {
        if (s.match(state.quote)) { state.quote = null; state.math = false; return 'string'; }
        if (!state.raw && s.match(/^\$\$?/)) { state.math = !state.math; return 'operator'; }
        if (!state.raw && s.match(/^\{[^{}]*\}/)) return 'variableName';
        if (s.match(/^\\./)) return state.math ? 'keyword' : 'escape';
        s.next();
        while (!s.eol() && !s.match(state.quote, false) && !['$', '\\', '{'].includes(s.peek())) s.next();
        return state.math ? 'keyword' : 'string';
      }
      if (s.eatSpace()) return null;
      if (s.match(/^\/\*/)) { state.comment = true; return 'comment'; }
      if (!state.css && s.match(/^#.*/)) return 'comment';
      const quote = s.match(/^(rf|fr|r|f)?("""|'''|"|')/);
      if (quote) { state.quote = quote[2]; state.raw = (quote[1] || '').includes('r'); return 'string'; }
      if (s.match(/^style\s*(?=\{)/)) { state.css = 1; return 'keyword'; }
      if (s.peek() === '{') { s.next(); if (state.css) state.css++; return 'bracket'; }
      if (s.peek() === '}') { s.next(); if (state.css && --state.css === 1) state.css = 0; return 'bracket'; }
      if (state.css && s.match(/^#[\da-f]{3,8}\b/i)) return 'atom';
      if (s.match(/^(?:\d+(?:\.\d*)?|\.\d+)(?:e[+-]?\d+)?/i)) return 'number';
      if (s.match(/^(?:for|in|not|and|or|while|break|continue|if|elif|else|return|def|function|import|export|from|as|true|false|True|False|None|null|auto|mm|cm|inch|pt|px|deg|rad|s|ms)\b/)) return 'keyword';
      if (s.match(/^[\w-]+(?=\s*(?:=|:))/)) return 'propertyName';
      if (s.match(/^[a-z_]\w*(?=\s*\()/i)) return 'variableName.function';
      if (s.match(/^[a-z_]\w*/i)) return 'variableName';
      s.next();
      return null;
    },
  });

  darkTheme = m.EditorView.theme({
    '&': { fontSize: '13.5px', height: '100%', lineHeight: '1.7', backgroundColor: '#10141b', color: '#e2ebf0' },
    '.cm-content': { fontFamily: 'var(--mono)', padding: '12px 0', caretColor: '#34d399' },
    '.cm-gutters': { backgroundColor: '#10141b', color: '#647280', border: 'none', paddingRight: '10px' },
    '.cm-activeLine, .cm-activeLineGutter': { backgroundColor: 'rgba(16, 164, 127, 0.07)' },
    '&.cm-focused .cm-selectionBackground, .cm-selectionBackground': { backgroundColor: 'rgba(16, 164, 127, 0.28) !important' },
    '.cm-scroller': { overflow: 'auto', minHeight: '0', height: '100%' },
    '.cm-cursor': { borderLeftColor: '#34d399' },
    '.cm-tooltip': { backgroundColor: '#1c222d', color: '#e8ecef', border: '1px solid rgba(255,255,255,0.14)', borderRadius: '8px', boxShadow: '0 12px 32px rgba(0,0,0,0.45)' },
    '.cm-tooltip-autocomplete ul li[aria-selected]': { backgroundColor: '#10a47f', color: '#ffffff' },
  }, { dark: true });

  lightTheme = m.EditorView.theme({
    '&': { fontSize: '13.5px', height: '100%', lineHeight: '1.7', backgroundColor: '#ffffff', color: '#1c272c' },
    '.cm-content': { fontFamily: 'var(--mono)', padding: '12px 0', caretColor: '#10a47f' },
    '.cm-gutters': { backgroundColor: '#fafbfd', color: '#8f9ca3', borderRight: '1px solid rgba(15,23,42,0.07)', paddingRight: '10px' },
    '.cm-activeLine, .cm-activeLineGutter': { backgroundColor: 'rgba(16, 164, 127, 0.06)' },
    '&.cm-focused .cm-selectionBackground, .cm-selectionBackground': { backgroundColor: 'rgba(16, 164, 127, 0.2) !important' },
    '.cm-scroller': { overflow: 'auto', minHeight: '0', height: '100%' },
    '.cm-cursor': { borderLeftColor: '#10a47f' },
    '.cm-tooltip': { backgroundColor: '#ffffff', color: '#1c272c', border: '1px solid rgba(15,23,42,0.14)', borderRadius: '8px', boxShadow: '0 8px 24px rgba(15,23,42,0.12)' },
    '.cm-tooltip-autocomplete ul li[aria-selected]': { backgroundColor: '#10a47f', color: '#ffffff' },
  });

  darkHighlight = m.HighlightStyle.define([
    { tag: m.tags.keyword, color: '#66dbb4' },
    { tag: m.tags.function(m.tags.variableName), color: '#7dd3fc' },
    { tag: m.tags.propertyName, color: '#a5d8c8' },
    { tag: m.tags.operator, color: '#8a99a8' },
    { tag: m.tags.string, color: '#c4e69a' },
    { tag: m.tags.number, color: '#e6b675' },
    { tag: m.tags.atom, color: '#f39c96' },
    { tag: m.tags.comment, color: '#647280', fontStyle: 'italic' },
  ]);

  lightHighlight = m.HighlightStyle.define([
    { tag: m.tags.keyword, color: '#08775b' },
    { tag: m.tags.function(m.tags.variableName), color: '#0f6a8a' },
    { tag: m.tags.propertyName, color: '#2b5e50' },
    { tag: m.tags.operator, color: '#64748b' },
    { tag: m.tags.string, color: '#2e7d32' },
    { tag: m.tags.number, color: '#a86214' },
    { tag: m.tags.atom, color: '#c0446c' },
    { tag: m.tags.comment, color: '#8c99a0', fontStyle: 'italic' },
  ]);
}

function buildExtensions(file) {
  const m = cm6;
  const langExts = [];
  if (file?.endsWith('.json')) {
    langExts.push(m.json());
  } else if (file && /\.(lay|laydoc|lcss|css)$/i.test(file)) {
    const queryFn = (_ed, f, method, offset = 0, params = {}) => nativeLangQuery(f, method, offset, params);
    const triggerSig = (v) => {
      const pos = v.state.selection.main.head;
      const doc = v.state.doc;
      nativeLangQuery(file, 'signature', pos).then((res) => {
        if (res && view === v && v.state.doc === doc && v.state.selection.main.head === pos) {
          v.dispatch({
            effects: signatureEffect.of({ pos, above: true, create: () => ({ dom: m.signatureDOM(res, v) }) }),
          });
        }
      });
    };
    const jumpDef = async (v) => {
      const res = await nativeLangQuery(file, 'definition', v.state.selection.main.head);
      if (!res) return;
      const target = Array.isArray(res) ? res[0] : res;
      if (target) emit('open-definition', { target, loadStylesheet: (uri) => nativeLangQuery(uri, 'stylesheetContent') });
    };

    langExts.push(
      m.colorDecorations({}, file, queryFn),
      m.helpTheme,
      /\.(lcss|css)$/i.test(file) ? m.css() : layLanguage,
      m.autocompletion({
        defaultKeymap: false,
        interactionDelay: 0,
        positionInfo: m.positionInfo,
        override: [
          async (ctx) => {
            const options = await nativeLangQuery(file, 'completions', ctx.pos);
            if (!options?.length) return null;
            return {
              from: Math.min(...options.map((o) => o.from)),
              to: ctx.pos,
              options: options.map(({ from, to, info, ...o }) => {
                const tail = Math.max(0, (to ?? ctx.pos) - ctx.pos);
                const text = o.apply ?? o.label;
                return {
                  ...o,
                  apply: tail
                    ? (v, comp, start, end) =>
                        v.dispatch({
                          ...m.insertCompletionText(v.state, text, start, end + tail),
                          annotations: m.pickedCompletion.of(comp),
                        })
                    : o.apply,
                  info: info ? () => m.helpDOM(info) : undefined,
                };
              }),
              validFor: /^[\w@./-]*$/,
            };
          },
        ],
      }),
      m.hoverTooltip(async (v, pos) => {
        const doc = v.state.doc;
        const res = await nativeLangQuery(file, 'hover', pos);
        if (!res || v.state.doc !== doc) return null;
        return { pos: res.from, end: res.to, above: true, create: () => ({ dom: m.helpDOM(res.contents) }) };
      }),
      m.linter(async (v) => {
        const doc = v.state.doc;
        const res = await nativeLangQuery(file, 'diagnostics');
        if (v.state.doc !== doc || !Array.isArray(res)) return [];
        return res.map((d) => ({
          ...d,
          from: Math.min(doc.length, Math.max(0, d.from ?? 0)),
          to: Math.min(doc.length, Math.max(0, d.to ?? 0)),
          actions: d.replacement
            ? [{ name: '改名', apply: (ed, from, to) => ed.dispatch({ changes: { from, to, insert: d.replacement } }) }]
            : undefined,
        }));
      }, { delay: 320 }),
      signatureField,
      m.Prec.highest(m.keymap.of([
        { key: 'Tab', run: (v) => !v.composing && (m.acceptCompletion(v) || m.indentMore(v)), shift: (v) => !v.composing && m.indentLess(v) },
        { key: 'Enter', run: (v) => { if (!v.composing) m.closeCompletion(v); return false; } },
        { key: 'Escape', run: (v) => {
          const hadSig = Boolean(v.state.field(signatureField, false));
          v.dispatch({ effects: signatureEffect.of(null) });
          return m.closeCompletion(v) || hadSig;
        } },
        ...m.completionKeymap
          .filter((b) => !['Enter', 'Escape'].includes(b.key))
          .map((b) => ({ ...b, run: (v) => !v.composing && b.run(v) })),
        { key: 'F12', run: (v) => { jumpDef(v); return true; } },
        { key: 'Mod-Shift-Space', run: (v) => { triggerSig(v); return true; } },
      ])),
    );
  }

  return [
    m.editingSetup,
    themeComp.of(props.isLight ? [lightTheme, m.syntaxHighlighting(lightHighlight)] : [darkTheme, m.syntaxHighlighting(darkHighlight)]),
    wrapComp.of(wrapping.value ? m.EditorView.lineWrapping : []),
    ...langExts,
    m.keymap.of([
      { key: 'Mod-s', preventDefault: true, run: () => { emit('save'); return true; } },
      { key: 'Mod-Enter', preventDefault: true, run: () => { emit('force-compile'); return true; } },
      { key: 'Shift-Alt-f', preventDefault: true, run: () => { emit('format'); return true; } },
    ]),
    m.EditorView.domEventHandlers({
      compositionstart: () => { composing = true; },
      compositionend: () => {
        composing = false;
        if (currentDocPath && view) emit('change', { path: currentDocPath, content: view.state.doc.toString() });
      },
    }),
    m.EditorView.updateListener.of((u) => {
      if (u.selectionSet || u.docChanged) {
        const head = u.state.selection.main.head;
        const line = u.state.doc.lineAt(head);
        cursorPos.value = { line: line.number, col: head - line.from + 1 };
      }
      if (!u.docChanged || suppressNext || !currentDocPath) return;
      if (!composing) emit('change', { path: currentDocPath, content: u.state.doc.toString() });
    }),
  ];
}

function applyDiagnosticsToCm(items) {
  if (!view || !cm6) return;
  const doc = view.state.doc;
  const mapped = [];
  const normCurrent = normalizePath(currentDocPath);
  for (const d of items || []) {
    if (d.file && normCurrent) {
      const normDiag = normalizePath(d.file);
      if (!samePath(normDiag, normCurrent) && !normCurrent.endsWith('/' + normDiag)) continue;
    }
    const lineNo = Math.max(1, Math.min(doc.lines, d.line || 1));
    const line = doc.line(lineNo);
    const from = Math.min(line.to, line.from + Math.max(0, (d.column || 1) - 1));
    const to = Math.min(line.to, Math.max(from + 1, line.to));
    mapped.push({
      from,
      to,
      severity: d.severity || 'error',
      message: d.code ? `[${d.code}] ${d.message}` : d.message,
    });
  }
  view.dispatch(cm6.setDiagnostics(view.state, mapped));
}

async function openDocument(path, text) {
  if (!cm6) {
    const m = await loadCm6();
    initStaticCm6(m);
  }
  currentDocPath = path;
  suppressNext = true;
  try {
    if (!view) {
      view = new cm6.EditorView({
        state: cm6.EditorState.create({ doc: text, extensions: buildExtensions(path) }),
        parent: editorHostRef.value,
      });
      view.contentDOM.setAttribute('spellcheck', 'false');
    } else {
      view.setState(cm6.EditorState.create({ doc: text, extensions: buildExtensions(path) }));
    }
    applyDiagnosticsToCm(props.diagnostics);
  } finally {
    suppressNext = false;
  }
}

function getText() {
  return view ? view.state.doc.toString() : '';
}

function replaceAllText(text) {
  if (!view) return false;
  const cur = view.state.doc.toString();
  if (cur === text) return false;
  const anchor = Math.min(view.state.selection.main.anchor, text.length);
  view.dispatch({ changes: { from: 0, to: cur.length, insert: text }, selection: { anchor } });
  return true;
}

function insertAtCursor(text) {
  if (!view) return;
  const sel = view.state.selection.main;
  view.dispatch({ changes: { from: sel.from, to: sel.to, insert: text }, selection: { anchor: sel.from + text.length } });
  view.focus();
}

function jumpTo(lineNo, colNo = 1) {
  if (!view) return;
  const doc = view.state.doc;
  const clamped = Math.max(1, Math.min(doc.lines, lineNo || 1));
  const line = doc.line(clamped);
  const pos = Math.min(line.to, line.from + Math.max(0, (colNo || 1) - 1));
  view.dispatch({ selection: { anchor: pos }, effects: cm6.EditorView.scrollIntoView(pos, { y: 'center' }) });
  view.focus();
}

function jumpToOffset(offset) {
  if (!view) return;
  const pos = Math.max(0, Math.min(view.state.doc.length, offset || 0));
  view.dispatch({ selection: { anchor: pos }, effects: cm6.EditorView.scrollIntoView(pos, { y: 'center' }) });
  view.focus();
}

function toggleWrap() {
  wrapping.value = !wrapping.value;
  if (view && cm6) {
    view.dispatch({ effects: wrapComp.reconfigure(wrapping.value ? cm6.EditorView.lineWrapping : []) });
  }
}

function swatchCount() {
  return editorHostRef.value?.querySelectorAll('.laymesh-color-swatch').length || 0;
}

watch(() => props.isLight, (light) => {
  if (!view || !cm6) return;
  view.dispatch({
    effects: themeComp.reconfigure(light ? [lightTheme, cm6.syntaxHighlighting(lightHighlight)] : [darkTheme, cm6.syntaxHighlighting(darkHighlight)]),
  });
});

watch(() => props.diagnostics, (items) => applyDiagnosticsToCm(items), { deep: true });

onMounted(async () => {
  const m = await loadCm6();
  if (!cm6) initStaticCm6(m);
});

onBeforeUnmount(() => {
  view?.destroy();
  view = null;
});

defineExpose({ openDocument, getText, replaceAllText, insertAtCursor, jumpTo, jumpToOffset, swatchCount });
</script>

<template>
  <section class="editor-pane">
    <!-- Multi-File Tab Strip -->
    <div class="tab-strip">
      <div class="tabs-scroll">
        <button
          v-for="tab in openTabs"
          :key="tab.path"
          class="etab"
          :class="{ active: tab.path === activePath }"
          @click="emit('select-tab', tab.path)"
          @auxclick.middle.prevent="emit('close-tab', tab.path)"
          :title="tab.path"
        >
          <AppIcon :name="tab.name.endsWith('.laydoc') ? 'deck' : tab.name.endsWith('.lcss') ? 'style' : 'lay'" :size="13" class="tab-ic" />
          <span class="tab-name">{{ tab.name }}</span>
          <span v-if="dirtySet.has(tab.path)" class="tab-dirty" />
          <span class="tab-close" @click.stop="emit('close-tab', tab.path)" title="关闭标签">
            <AppIcon name="close" :size="11" />
          </span>
        </button>
      </div>
      <div class="tab-actions">
        <button v-if="canBeEntry" class="btn ghost" style="height:24px;font-size:11.5px;" @click="emit('set-entry', activePath)">
          设为入口
        </button>
        <button class="btn ghost icon-only" style="height:24px;width:24px;" @click="emit('format')" title="格式化代码 (Shift+Alt+F)">
          <AppIcon name="format" :size="14" />
        </button>
        <button
          class="btn ghost icon-only"
          :class="{ active: wrapping }"
          style="height:24px;width:24px;"
          @click="toggleWrap"
          title="切换自动换行"
        >
          <AppIcon name="notes" :size="14" />
        </button>
      </div>
    </div>

    <!-- Breadcrumb Bar -->
    <div class="crumb-bar">
      <span class="crumb-path">{{ shortRel || '未打开文件' }}</span>
      <span class="crumb-pos">Ln {{ cursorPos.line }}, Col {{ cursorPos.col }}</span>
    </div>

    <!-- CodeMirror 6 Host -->
    <div class="cm-host" ref="editorHostRef" />

    <!-- Diagnostics Drawer -->
    <div v-if="diagnostics.length" class="diag-drawer">
      <button
        v-for="(d, idx) in diagnostics"
        :key="idx"
        class="diag-row"
        :class="d.severity"
        @click="emit('jump-diagnostic', d)"
      >
        <span class="diag-tag">{{ d.code || (d.severity === 'error' ? 'ERR' : 'WARN') }}</span>
        <span class="diag-msg">{{ d.message }}</span>
        <span class="diag-loc">{{ (d.file || '').split(/[\\/]/).pop() }}:{{ d.line || 1 }}:{{ d.column || 1 }}</span>
      </button>
    </div>
  </section>
</template>

<style scoped>
.editor-pane {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-width: 0;
  min-height: 0;
  background: var(--code-bg);
}
.tab-strip {
  display: flex;
  align-items: center;
  height: 35px;
  background: var(--panel);
  border-bottom: 1px solid var(--line);
  padding: 0 6px 0 0;
  user-select: none;
}
.tabs-scroll {
  flex: 1;
  display: flex;
  align-items: stretch;
  overflow-x: auto;
  min-width: 0;
  height: 100%;
}
.etab {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 0 10px 0 12px;
  font-size: 12px;
  color: var(--subtle);
  border-right: 1px solid var(--line);
  border-top: 2px solid transparent;
  background: transparent;
  white-space: nowrap;
  transition: background 0.12s var(--ease), color 0.12s var(--ease);
}
.etab:hover { background: var(--hover); color: var(--text); }
.etab.active {
  background: var(--code-bg);
  color: var(--text);
  border-top-color: var(--brand);
  font-weight: 500;
}
.tab-ic { color: var(--subtle); }
.etab.active .tab-ic { color: var(--brand-text); }
.tab-dirty { width: 6px; height: 6px; border-radius: 50%; background: var(--amber); }
.tab-close {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 16px;
  height: 16px;
  border-radius: 4px;
  opacity: 0.45;
}
.tab-close:hover { opacity: 1; background: var(--hover); }
.tab-actions { display: flex; align-items: center; gap: 3px; padding-left: 6px; }

.crumb-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 26px;
  padding: 0 12px;
  background: var(--code-bg);
  border-bottom: 1px solid var(--line);
  font: 11px/1 var(--mono);
  color: var(--subtle);
  user-select: none;
}

.cm-host { flex: 1; min-height: 0; overflow: hidden; }
.cm-host :deep(.cm-editor) { height: 100%; }

.diag-drawer {
  border-top: 1px solid var(--line);
  background: var(--panel);
  max-height: 136px;
  overflow: auto;
}
.diag-row {
  width: 100%;
  display: flex;
  align-items: baseline;
  gap: 8px;
  padding: 6px 12px;
  border-bottom: 1px solid var(--line);
  font: 11.5px/1.4 var(--mono);
  text-align: left;
}
.diag-row:hover { background: var(--hover); }
.diag-tag { font-weight: 700; flex-shrink: 0; }
.diag-row.error .diag-tag { color: var(--danger); }
.diag-row.warning .diag-tag { color: var(--amber); }
.diag-msg { flex: 1; color: var(--text); }
.diag-loc { color: var(--subtle); font-size: 11px; flex-shrink: 0; }
</style>
