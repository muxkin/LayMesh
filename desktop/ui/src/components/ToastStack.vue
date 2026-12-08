<script setup>
import AppIcon from './AppIcon.vue';

defineProps({
  toasts: { type: Array, default: () => [] },
});

const emit = defineEmits(['dismiss', 'reveal']);
</script>

<template>
  <div class="toast-stack" aria-live="polite">
    <div v-for="t in toasts" :key="t.id" class="toast" :class="t.kind || 'ok'">
      <div class="t-ic">
        <AppIcon :name="t.kind === 'error' ? 'close' : 'check'" :size="14" />
      </div>
      <div class="t-body">
        <div class="t-title">{{ t.title }}</div>
        <div v-if="t.detail" class="t-detail">{{ t.detail }}</div>
      </div>
      <button v-if="t.revealPath" class="t-action" @click="emit('reveal', t.revealPath)">查看 ↗</button>
      <button class="t-close" @click="emit('dismiss', t.id)"><AppIcon name="close" :size="12" /></button>
    </div>
  </div>
</template>

<style scoped>
.toast-stack {
  position: fixed;
  right: 16px;
  bottom: 34px;
  z-index: 800;
  display: flex;
  flex-direction: column;
  gap: 8px;
  pointer-events: none;
}
.toast {
  pointer-events: auto;
  min-width: 280px;
  max-width: 380px;
  padding: 10px 12px;
  border-radius: var(--radius-lg);
  background: var(--float);
  border: 1px solid var(--line-strong);
  box-shadow: var(--shadow);
  display: flex;
  align-items: center;
  gap: 10px;
}
.t-ic {
  width: 24px;
  height: 24px;
  border-radius: 50%;
  background: var(--brand-soft);
  color: var(--brand-text);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}
.toast.error .t-ic { background: var(--danger-bg); color: var(--danger); }
.t-body { flex: 1; min-width: 0; }
.t-title { font-size: 12.5px; font-weight: 600; color: var(--text); }
.t-detail { font: 11px/1.35 var(--mono); color: var(--subtle); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.t-action { font-size: 12px; font-weight: 500; color: var(--brand-text); white-space: nowrap; }
.t-action:hover { text-decoration: underline; }
.t-close { color: var(--subtle); padding: 2px; }
.t-close:hover { color: var(--text); }
</style>
