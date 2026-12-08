<script setup>
import { ref, computed, watch, nextTick } from 'vue';
import AppIcon from './AppIcon.vue';

const props = defineProps({
  open: { type: Boolean, default: false },
  commands: { type: Array, default: () => [] }, // [{ id, label, shortcut, icon, group, run }]
});

const emit = defineEmits(['close', 'execute']);

const query = ref('');
const selected = ref(0);
const inputRef = ref(null);

const filtered = computed(() => {
  const q = query.value.trim().toLowerCase();
  if (!q) return props.commands;
  return props.commands.filter(
    (c) => c.label.toLowerCase().includes(q) || (c.group || '').toLowerCase().includes(q)
  );
});

watch(() => props.open, async (val) => {
  if (val) {
    query.value = '';
    selected.value = 0;
    await nextTick();
    inputRef.value?.focus();
  }
});

watch(filtered, () => {
  if (selected.value >= filtered.value.length) selected.value = 0;
});

function onKeydown(e) {
  if (e.key === 'Escape') { e.preventDefault(); emit('close'); return; }
  if (e.key === 'ArrowDown') { e.preventDefault(); selected.value = (selected.value + 1) % Math.max(1, filtered.value.length); return; }
  if (e.key === 'ArrowUp') { e.preventDefault(); selected.value = (selected.value - 1 + Math.max(1, filtered.value.length)) % Math.max(1, filtered.value.length); return; }
  if (e.key === 'Enter' && filtered.value[selected.value]) {
    e.preventDefault();
    runItem(filtered.value[selected.value]);
  }
}

function runItem(item) {
  emit('close');
  emit('execute', item);
}
</script>

<template>
  <div v-if="open" class="cp-backdrop" @pointerdown.self="emit('close')">
    <div class="cp-box" role="dialog" aria-label="命令面板" @keydown="onKeydown">
      <div class="cp-head">
        <AppIcon name="command" :size="15" class="cp-brand" />
        <input ref="inputRef" v-model="query" placeholder="搜索命令、文件或切换页面..." />
        <span class="kbd">Esc</span>
      </div>

      <div class="cp-list">
        <div v-if="!filtered.length" class="cp-empty">没有匹配的命令或文件</div>
        <button
          v-for="(item, idx) in filtered"
          :key="item.id"
          class="cp-row"
          :class="{ active: idx === selected }"
          @mouseenter="selected = idx"
          @click="runItem(item)"
        >
          <AppIcon :name="item.icon || 'sparkles'" :size="14" class="cp-ic" />
          <span class="cp-label">{{ item.label }}</span>
          <span v-if="item.group" class="cp-group">{{ item.group }}</span>
          <span v-if="item.shortcut" class="kbd">{{ item.shortcut }}</span>
        </button>
      </div>

      <div class="cp-foot">
        <span>↑↓ 选择</span>
        <span>↵ 执行</span>
        <span>Esc 关闭</span>
      </div>
    </div>
  </div>
</template>

<style scoped>
.cp-backdrop {
  position: fixed;
  inset: 0;
  z-index: 700;
  background: rgba(8, 10, 14, 0.52);
  backdrop-filter: blur(4px);
  display: flex;
  justify-content: center;
  align-items: flex-start;
  padding-top: 12vh;
}
.cp-box {
  width: 540px;
  max-width: 92vw;
  background: var(--panel);
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow);
  overflow: hidden;
  display: flex;
  flex-direction: column;
}
.cp-head {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 12px 14px;
  border-bottom: 1px solid var(--line);
}
.cp-brand { color: var(--brand-text); }
.cp-head input {
  flex: 1;
  border: 0;
  background: transparent;
  outline: none;
  font-size: 13.5px;
  color: var(--text);
}
.cp-list { max-height: 360px; overflow: auto; padding: 6px; display: flex; flex-direction: column; gap: 2px; }
.cp-row {
  display: flex;
  align-items: center;
  gap: 9px;
  padding: 8px 10px;
  border-radius: var(--radius);
  font-size: 13px;
  color: var(--muted);
  text-align: left;
}
.cp-row.active { background: var(--brand-soft); color: var(--text); }
.cp-row.active .cp-ic { color: var(--brand-text); }
.cp-label { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.cp-group { font-size: 11px; color: var(--subtle); }
.cp-empty { padding: 20px; text-align: center; color: var(--subtle); font-size: 12.5px; }
.cp-foot {
  display: flex;
  gap: 14px;
  padding: 8px 14px;
  border-top: 1px solid var(--line);
  background: var(--float);
  font-size: 11px;
  color: var(--subtle);
}
</style>
