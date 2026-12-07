<script setup lang="ts">
export type ValuePillTone = "neutral" | "green" | "orange" | "red" | "accent";

withDefaults(
  defineProps<{
    tone?: ValuePillTone;
  }>(),
  { tone: "neutral" },
);
</script>

<template>
  <span class="aui-value-pill" :class="`tone-${tone}`">
    <slot />
  </span>
</template>

<style scoped>
.aui-value-pill {
  display: inline-flex;
  align-items: center;
  margin: 0 2px;
  border-radius: var(--aui-radius-pill);
  padding: 0 6px;
  vertical-align: middle;
  font-size: 12px;
  font-weight: 500;
}

.tone-neutral {
  background: var(--aui-field);
  color: var(--aui-ink-2);
  box-shadow: var(--aui-shadow-hairline);
}

.tone-green {
  background: var(--aui-success-tint);
  color: var(--aui-success);
  box-shadow: 0 0 0 1px color-mix(in oklch, var(--aui-success) 28%, transparent);
}

.tone-orange {
  background: var(--aui-warning-tint);
  color: var(--aui-warning);
  box-shadow: 0 0 0 1px color-mix(in oklch, var(--aui-warning) 28%, transparent);
}

.tone-red {
  background: var(--aui-danger-tint);
  color: var(--aui-danger);
  box-shadow: 0 0 0 1px color-mix(in oklch, var(--aui-danger) 28%, transparent);
}

.tone-accent {
  background: var(--aui-accent-tint);
  color: var(--aui-accent-ink);
  box-shadow: 0 0 0 1px color-mix(in oklch, var(--aui-accent) 28%, transparent);
}
</style>
