<script setup lang="ts">
import type { Tone } from "../../protocol/types";

withDefaults(
  defineProps<{
    tone?: Tone;
    dot?: boolean;
  }>(),
  { tone: "neutral", dot: true },
);
</script>

<template>
  <span class="aui-status-pill" :class="`tone-${tone}`">
    <span v-if="dot" class="aui-status-dot" />
    <slot />
  </span>
</template>

<style scoped>
.aui-status-pill {
  display: inline-flex;
  height: 24px;
  align-items: center;
  gap: 6px;
  border-radius: var(--aui-radius-pill);
  padding: 0 10px;
  font-size: 12.5px;
  font-weight: 500;
  line-height: 1;
}
.aui-status-dot {
  width: 6px;
  height: 6px;
  border-radius: var(--aui-radius-pill);
  flex-shrink: 0;
}
.tone-success { background: var(--aui-success-tint); color: var(--aui-success); }
.tone-success .aui-status-dot { background: var(--aui-success); }
.tone-warning { background: var(--aui-warning-tint); color: var(--aui-warning); }
.tone-warning .aui-status-dot { background: var(--aui-warning); }
.tone-danger { background: var(--aui-danger-tint); color: var(--aui-danger); }
.tone-danger .aui-status-dot { background: var(--aui-danger); }
.tone-accent { background: var(--aui-accent-tint); color: var(--aui-accent-ink); }
.tone-accent .aui-status-dot { background: var(--aui-accent); }
.tone-neutral { background: var(--aui-inset); color: var(--aui-ink-2); }
.tone-neutral .aui-status-dot { background: var(--aui-ink-3); }
</style>
