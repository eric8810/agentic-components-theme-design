<script setup lang="ts">
import type { Appearance } from "../../composables/useTheme";

const props = withDefaults(
  defineProps<{
    modelValue: Appearance;
    compact?: boolean;
  }>(),
  { compact: false },
);

const emit = defineEmits<{
  "update:modelValue": [value: Appearance];
}>();

function toggleTheme() {
  emit("update:modelValue", props.modelValue === "dark" ? "light" : "dark");
}
</script>

<template>
  <button
    v-if="compact"
    type="button"
    class="aui-theme-compact"
    :aria-label="modelValue === 'dark' ? 'Switch to light mode' : 'Switch to dark mode'"
    :title="modelValue === 'dark' ? 'Switch to light mode' : 'Switch to dark mode'"
    @click="toggleTheme"
  >
    <svg
      v-if="modelValue === 'dark'"
      width="15"
      height="15"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="2.1"
      stroke-linecap="round"
    >
      <circle cx="12" cy="12" r="4" fill="currentColor" stroke="none" />
      <path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" />
    </svg>
    <svg v-else width="14" height="14" viewBox="0 0 24 24" fill="currentColor">
      <path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z" />
    </svg>
  </button>

  <div v-else class="aui-theme-toggle" role="group" aria-label="Color theme">
    <span
      aria-hidden="true"
      class="aui-theme-thumb"
      :style="{ transform: modelValue === 'dark' ? 'translateX(28px)' : 'translateX(0)' }"
    />
    <button
      type="button"
      aria-label="Light mode"
      :aria-pressed="modelValue === 'light'"
      class="aui-theme-btn"
      :class="{ active: modelValue === 'light' }"
      @click="emit('update:modelValue', 'light')"
    >
      <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round">
        <circle cx="12" cy="12" r="4" fill="currentColor" stroke="none" />
        <path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" />
      </svg>
    </button>
    <button
      type="button"
      aria-label="Dark mode"
      :aria-pressed="modelValue === 'dark'"
      class="aui-theme-btn"
      :class="{ active: modelValue === 'dark' }"
      @click="emit('update:modelValue', 'dark')"
    >
      <svg width="12.5" height="12.5" viewBox="0 0 24 24" fill="currentColor">
        <path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z" />
      </svg>
    </button>
  </div>
</template>

<style scoped>
.aui-theme-compact {
  display: inline-flex;
  width: 36px;
  height: 32px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-control);
  color: var(--aui-ink-2);
  transition: background-color 120ms ease, color 120ms ease, transform 150ms ease;
}

.aui-theme-compact:hover {
  background: var(--aui-hover-strong);
  color: var(--aui-ink);
}

.aui-theme-compact:active {
  transform: scale(0.94);
}

.aui-theme-toggle {
  position: relative;
  display: inline-grid;
  height: 32px;
  flex-shrink: 0;
  grid-template-columns: repeat(2, 28px);
  align-items: center;
  border-radius: var(--aui-radius-control);
  background: var(--aui-hover-strong);
  padding: 2px;
}

.aui-theme-thumb {
  position: absolute;
  top: 2px;
  bottom: 2px;
  left: 2px;
  width: 28px;
  border-radius: 6px;
  background: var(--aui-surface);
  box-shadow: var(--aui-shadow-btn);
  transition: transform 200ms var(--aui-ease-out-strong);
}

.aui-theme-btn {
  position: relative;
  z-index: 1;
  display: flex;
  width: 28px;
  height: 28px;
  align-items: center;
  justify-content: center;
  border-radius: 6px;
  color: var(--aui-ink-3);
  transition: color 150ms ease;
}

.aui-theme-btn:hover {
  color: var(--aui-ink-2);
}

.aui-theme-btn.active {
  color: var(--aui-ink);
}
</style>
