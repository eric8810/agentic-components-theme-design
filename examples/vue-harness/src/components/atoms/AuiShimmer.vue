<script setup lang="ts">
withDefaults(
  defineProps<{
    durationMs?: number;
  }>(),
  { durationMs: 1800 },
);
</script>

<template>
  <span
    class="aui-shimmer"
    :style="{ animationDuration: `${durationMs}ms` }"
  >
    <slot />
  </span>
</template>
