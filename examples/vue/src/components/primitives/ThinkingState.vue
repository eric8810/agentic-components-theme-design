<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import type { TraceRow } from "../../protocol/types";

const props = withDefaults(
  defineProps<{
    status: "active" | "settled";
    activeLabel?: string;
    doneLabel?: string;
    rows: TraceRow[];
    defaultExpanded?: boolean;
  }>(),
  {
    activeLabel: "Thinking",
    doneLabel: "Thought for 2.4 seconds",
    defaultExpanded: true,
  },
);

const manualExpanded = ref<boolean | null>(null);
const autoExpanded = ref(props.defaultExpanded);
const expanded = computed(() => manualExpanded.value ?? autoExpanded.value);

const traceRef = ref<HTMLElement | null>(null);
const lineHeight = ref(0);
let ro: ResizeObserver | null = null;

function measureRail() {
  if (!traceRef.value) return;
  lineHeight.value = traceRef.value.offsetHeight;
}

watch(
  () => props.status,
  (next, prev) => {
    if (prev === "active" && next === "settled") {
      autoExpanded.value = false;
    } else if (next === "active") {
      autoExpanded.value = true;
    }
  },
);

watch(
  [() => props.rows.length, expanded],
  async () => {
    await nextTick();
    measureRail();
  },
);

onMounted(() => {
  measureRail();
  if (traceRef.value && typeof ResizeObserver !== "undefined") {
    ro = new ResizeObserver(measureRail);
    ro.observe(traceRef.value);
  }
});

onUnmounted(() => {
  ro?.disconnect();
});

function toggle() {
  manualExpanded.value = !expanded.value;
}
</script>

<template>
  <div class="aui-thinking">
    <button
      type="button"
      class="aui-thinking-header"
      :aria-expanded="expanded"
      @click="toggle"
    >
      <svg
        width="15"
        height="15"
        viewBox="0 0 24 24"
        :fill="status === 'active' ? 'var(--aui-ink-2)' : 'var(--aui-ink-3)'"
        aria-hidden="true"
      >
        <path d="M12 2l2.4 7.2L22 12l-7.6 2.8L12 22l-2.4-7.2L2 12l7.6-2.8z" />
      </svg>
      <span role="status">
        <span v-if="status === 'active'" class="aui-shimmer aui-thinking-title">{{ activeLabel }}</span>
        <span v-else class="aui-thinking-title done">{{ doneLabel }}</span>
      </span>
      <svg
        width="14"
        height="14"
        viewBox="0 0 24 24"
        fill="none"
        stroke="var(--aui-ink-3)"
        stroke-width="2.2"
        stroke-linecap="round"
        stroke-linejoin="round"
        class="aui-chevron"
        :class="{ open: expanded }"
      >
        <path d="M6 9l6 6 6-6" />
      </svg>
    </button>

    <div class="aui-trace-collapse" :class="{ open: expanded }">
      <div class="aui-trace-overflow">
        <div class="aui-trace-wrap">
          <span
            aria-hidden="true"
            class="aui-trace-rail"
            :style="{ height: `${expanded && lineHeight ? Math.max(0, lineHeight - 2) : 0}px` }"
          />
          <div ref="traceRef" class="aui-trace-body">
            <div
              v-for="(row, i) in rows"
              :key="row.id"
              class="aui-trace-row"
              :style="{ animationDelay: `${i * 70}ms` }"
            >
              <svg
                v-if="row.status === 'done'"
                width="14"
                height="14"
                viewBox="0 0 24 24"
                fill="none"
                stroke="var(--aui-ink-3)"
                stroke-width="2.4"
                stroke-linecap="round"
                stroke-linejoin="round"
                class="aui-shrink"
              >
                <path d="M20 6L9 17l-5-5" />
              </svg>
              <span v-else class="aui-mini-spinner aui-shrink" />

              <span class="aui-trace-primary">{{ row.primary }}</span>
              <span
                v-if="row.secondary"
                class="aui-trace-secondary"
                :class="{ 'font-mono': row.mono }"
              >
                {{ row.secondary }}
              </span>
              <span v-if="row.add !== undefined" class="font-mono tabular-nums aui-trace-diff">
                <span class="diff-add">+{{ row.add }}</span>
                <span v-if="row.del" class="diff-del"> −{{ row.del }}</span>
              </span>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.aui-thinking {
  display: flex;
  flex-direction: column;
  max-width: 440px;
}
.aui-thinking-header {
  display: inline-flex;
  width: fit-content;
  align-items: center;
  gap: 8px;
  margin: 0 -6px;
  padding: 4px 6px;
  border-radius: var(--aui-radius-control);
  transition: background-color 100ms ease;
}
.aui-thinking-header:hover {
  background: var(--aui-hover-strong);
}
.aui-thinking-title {
  font-size: 13px;
  font-weight: 500;
  white-space: nowrap;
}
.aui-thinking-title.done {
  color: var(--aui-ink-2);
}
.aui-chevron {
  transition: transform 300ms var(--aui-ease-out-strong);
}
.aui-chevron.open {
  transform: rotate(180deg);
}
.aui-trace-collapse {
  display: grid;
  grid-template-rows: 0fr;
  opacity: 0;
  transition:
    grid-template-rows 400ms var(--aui-ease-out-strong),
    opacity 320ms var(--aui-ease-out-strong);
}
.aui-trace-collapse.open {
  grid-template-rows: 1fr;
  opacity: 1;
}
.aui-trace-overflow {
  overflow: hidden;
}
.aui-trace-wrap {
  position: relative;
  margin-top: 4px;
  margin-left: 5px;
  padding-left: 16px;
}
.aui-trace-rail {
  position: absolute;
  top: 2px;
  left: 3px;
  width: 1px;
  background: var(--aui-line);
  transition: height 500ms var(--aui-ease-out-strong);
}
.aui-trace-body {
  padding: 4px 0;
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.aui-trace-row {
  display: flex;
  min-height: 26px;
  align-items: center;
  gap: 8px;
  border-radius: var(--aui-radius-chip);
  padding: 2px 6px;
  animation: aui-fade-up 320ms var(--aui-ease-out-strong) both;
}
.aui-trace-primary {
  font-size: 12.5px;
  font-weight: 500;
  color: var(--aui-ink);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.aui-trace-secondary {
  font-size: 11.5px;
  color: var(--aui-ink-3);
  flex-shrink: 0;
}
.aui-trace-diff {
  font-size: 11px;
  flex-shrink: 0;
}
.diff-add { color: var(--aui-success); }
.diff-del { color: var(--aui-danger); }
.aui-shrink { flex-shrink: 0; }
.aui-mini-spinner {
  width: 12px;
  height: 12px;
  border-radius: var(--aui-radius-pill);
  border: 1.5px solid var(--aui-line-strong);
  border-top-color: var(--aui-ink-2);
  animation: aui-spin 700ms linear infinite;
}
</style>
