<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";

const props = withDefaults(
  defineProps<{
    label?: string;
    variant?: "Drive" | "Dots" | "Orbit";
  }>(),
  { label: "Thinking", variant: "Drive" },
);

const CHEVRON = Array.from({ length: 9 }, (_, i) => {
  const r = Math.floor(i / 3);
  const c = i % 3;
  return (c + Math.abs(r - 1)) * 90;
});
const ORBIT_ORDER = [0, 1, 2, 5, 8, 7, 6, 3];
const ORBIT = Array.from({ length: 9 }, (_, i) => {
  const k = ORBIT_ORDER.indexOf(i);
  return k === -1 ? null : k * 110;
});

const pattern = computed(() => {
  if (props.variant === "Orbit") return { delays: ORBIT, dur: 950, round: false };
  if (props.variant === "Dots") return { delays: CHEVRON, dur: 650, round: true };
  return { delays: CHEVRON, dur: 650, round: false };
});

const ds = ref(0);
let timer: ReturnType<typeof setInterval> | null = null;
onMounted(() => {
  timer = setInterval(() => {
    ds.value += 1;
  }, 100);
});
onUnmounted(() => {
  if (timer) clearInterval(timer);
});

const elapsed = computed(() => {
  const total = ds.value / 10;
  if (total < 60) return `${total.toFixed(1)}s`;
  return `${Math.floor(total / 60)}m ${(total % 60).toFixed(1)}s`;
});
</script>

<template>
  <div role="status" class="aui-loading">
    <span aria-hidden="true" class="aui-pixel-grid">
      <span
        v-for="(delay, idx) in pattern.delays"
        :key="idx"
        class="aui-pixel-cell"
        :class="{ round: pattern.round }"
        :style="{
          opacity: delay === null ? 0.07 : 0.15,
          animation:
            delay === null
              ? 'none'
              : `aui-pixel-on ${pattern.dur}ms ease-in-out ${delay}ms infinite`,
        }"
      />
    </span>
    <span class="aui-shimmer aui-loading-label">{{ label }}</span>
    <span class="font-mono tabular-nums aui-loading-time">{{ elapsed }}</span>
  </div>
</template>

<style scoped>
.aui-loading {
  display: inline-flex;
  align-items: center;
  gap: 10px;
}
.aui-pixel-grid {
  display: grid;
  flex-shrink: 0;
  grid-template-columns: repeat(3, 4px);
  gap: 1.5px;
}
.aui-pixel-cell {
  width: 4px;
  height: 4px;
  border-radius: 1px;
  background: var(--aui-ink);
}
.aui-pixel-cell.round {
  border-radius: var(--aui-radius-pill);
}
.aui-loading-label {
  font-size: 13px;
  font-weight: 500;
}
.aui-loading-time {
  font-size: 12px;
  color: var(--aui-ink-3);
}
</style>
