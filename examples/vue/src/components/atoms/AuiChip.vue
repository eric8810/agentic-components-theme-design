<script setup lang="ts">
withDefaults(
  defineProps<{
    tone?: "neutral" | "accent" | "warning";
  }>(),
  { tone: "neutral" },
);
</script>

<template>
  <code class="aui-chip font-mono" :class="`tone-${tone}`"><slot /></code>
</template>

<style scoped>
.aui-chip {
  display: inline-flex;
  flex-shrink: 0;
  white-space: nowrap;
  align-items: center;
  border-radius: var(--aui-radius-chip);
  padding: 2px 6px;
  font-size: 11.5px;
  line-height: 1.1;
  vertical-align: -1px;
}
.tone-neutral { background: var(--aui-inset); color: var(--aui-ink-2); }
.tone-accent { background: var(--aui-accent-tint); color: var(--aui-accent-ink); }
.tone-warning { background: var(--aui-warning-tint); color: var(--aui-warning); }
</style>
