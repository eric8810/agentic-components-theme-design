<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";

export type ThinkingVariant = "Steps" | "Reasoning" | "Search" | "Coding";

export type ThinkingRow = {
  primary: string;
  secondary?: string;
  mono?: boolean;
  add?: number;
  del?: number;
  href?: string;
};

const props = withDefaults(
  defineProps<{
    variant?: ThinkingVariant;
    rows?: ThinkingRow[];
    active?: string;
    done?: string;
  }>(),
  {
    variant: "Steps",
  },
);

const emit = defineEmits<{
  settled: [];
}>();

const STAGES = [800, 600, 1800, 2600, 1600];

const VARIANTS: Record<
  ThinkingVariant,
  { active: string; done: string; rows: ThinkingRow[]; query?: string }
> = {
  Steps: {
    active: "Thinking",
    done: "Thought for 4 seconds",
    rows: [
      { primary: "Reading flavor briefs" },
      { primary: "Scanning supplier lists" },
      { primary: "Comparing tasting notes", secondary: "6 flavors" },
      { primary: "Writing the scoop report" },
    ],
  },
  Reasoning: {
    active: "Thinking",
    done: "Thought for 4 seconds",
    rows: [
      { primary: "Summer demand spikes for stone-fruit flavors — peach and apricot lead." },
      { primary: "I should check cone inventory before promoting a waffle-bowl special." },
    ],
  },
  Search: {
    active: "Searching the web",
    done: "Searched the web",
    query: "best waffle cone supplier",
    rows: [
      { primary: "Joy Cone", secondary: "joycone.com", href: "https://joycone.com/fs_products/waffle-cones/" },
      {
        primary: "WebstaurantStore",
        secondary: "webstaurantstore.com",
        href: "https://www.webstaurantstore.com/ice-cream-shop-supplies.html",
      },
      { primary: "The Konery", secondary: "thekonery.com", href: "https://www.thekonery.com/" },
    ],
  },
  Coding: {
    active: "Running tools",
    done: "Ran 3 tools",
    rows: [
      { primary: "Read", secondary: "flavors.ts", mono: true },
      { primary: "Edit", secondary: "ChurnSchedule.tsx", mono: true, add: 74, del: 41 },
      { primary: "Run", secondary: "npm run freeze", mono: true },
    ],
  },
};

const TONES = ["tone-accent", "tone-warning", "tone-success"];

const stage = ref(0);
const manualExpanded = ref<boolean | null>(null);
const selectedTool = ref<string | null>(null);
const traceRef = ref<HTMLElement | null>(null);
const lineHeight = ref(0);
let timer: ReturnType<typeof setTimeout> | null = null;
let settledEmitted = false;

function scheduleStage() {
  if (timer) clearTimeout(timer);
  if (stage.value >= STAGES.length - 1) return;
  timer = setTimeout(() => {
    stage.value += 1;
    scheduleStage();
  }, STAGES[stage.value]);
}

onMounted(() => {
  scheduleStage();
});

onUnmounted(() => {
  if (timer) clearTimeout(timer);
});

const base = computed(() => VARIANTS[props.variant] ?? VARIANTS.Steps);
const resolved = computed(() => ({
  ...base.value,
  rows: props.rows ?? base.value.rows,
  active: props.active ?? base.value.active,
  done: props.done ?? base.value.done,
}));

const autoExpanded = computed(() => stage.value >= 1 && stage.value < 4);
const expanded = computed(() => manualExpanded.value ?? autoExpanded.value);
const working = computed(() => stage.value < 3);
const visibleCount = computed(() =>
  stage.value < 2
    ? 0
    : stage.value === 2
      ? Math.min(2, resolved.value.rows.length)
      : resolved.value.rows.length,
);

const visibleRows = computed(() => resolved.value.rows.slice(0, visibleCount.value));

watch(working, (isWorking) => {
  if (!isWorking && !settledEmitted) {
    settledEmitted = true;
    emit("settled");
  }
});

watch(
  [visibleCount, expanded, () => props.variant, stage],
  async () => {
    await nextTick();
    if (traceRef.value) {
      lineHeight.value = traceRef.value.offsetHeight;
    }
  },
  { immediate: true },
);

function toggleExpanded() {
  manualExpanded.value = !expanded.value;
}
</script>

<template>
  <div
    class="aui-thinking-root"
    :style="{
      minHeight: working || expanded ? '176px' : undefined,
    }"
  >
    <button
      type="button"
      :aria-expanded="expanded"
      class="aui-thinking-trigger"
      @click="toggleExpanded"
    >
      <span class="aui-thinking-icon" :class="{ working }">
        <slot name="icon">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
            <path d="M12 2l2.4 7.2L22 12l-7.6 2.8L12 22l-2.4-7.2L2 12l7.6-2.8z" />
          </svg>
        </slot>
      </span>
      <span role="status" class="aui-thinking-status">
        <span v-if="working" class="aui-shimmer aui-thinking-label">{{ resolved.active }}</span>
        <span v-else class="aui-thinking-done">{{ resolved.done }}</span>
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
        class="aui-thinking-chevron"
        :class="{ open: expanded }"
      >
        <path d="M6 9l6 6 6-6" />
      </svg>
    </button>

    <div class="aui-thinking-collapse" :class="{ open: expanded }">
      <div class="aui-thinking-clip">
        <div class="aui-thinking-body">
          <span
            aria-hidden="true"
            class="aui-thinking-rail"
            :style="{ height: lineHeight ? `${Math.max(0, lineHeight - 2)}px` : '0px' }"
          />
          <div ref="traceRef" class="aui-thinking-rows">
            <div v-if="resolved.query" class="aui-thinking-query" :class="{ animated: expanded }">
              <svg
                width="14"
                height="14"
                viewBox="0 0 24 24"
                fill="none"
                stroke="var(--aui-ink-3)"
                stroke-width="2"
                stroke-linecap="round"
                class="shrink-0"
              >
                <circle cx="11" cy="11" r="7" />
                <path d="M21 21l-4.3-4.3" />
              </svg>
              <span class="aui-query-text">{{ resolved.query }}</span>
            </div>

            <template v-for="(row, idx) in visibleRows" :key="row.primary">
              <a
                v-if="variant === 'Search'"
                :href="row.href"
                target="_blank"
                rel="noreferrer"
                class="aui-trace-row is-interactive"
                :style="{ animationDelay: `${idx * 120}ms` }"
              >
                <span class="aui-search-dot" :class="TONES[idx % 3]">
                  <svg width="9" height="9" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5">
                    <circle cx="12" cy="12" r="9" />
                    <path d="M3.5 12h17M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18" />
                  </svg>
                </span>
                <span class="aui-row-primary animated-underline">{{ row.primary }}</span>
                <span v-if="row.secondary" class="aui-row-secondary">{{ row.secondary }}</span>
              </a>

              <button
                v-else-if="variant === 'Coding'"
                type="button"
                :aria-pressed="selectedTool === row.primary"
                class="aui-trace-row is-interactive"
                :class="{ selected: selectedTool === row.primary }"
                :style="{ animationDelay: `${idx * 120}ms` }"
                @click="selectedTool = selectedTool === row.primary ? null : row.primary"
              >
                <span class="aui-row-primary">{{ row.primary }}</span>
                <span v-if="row.secondary" class="aui-row-secondary" :class="{ 'font-mono': row.mono }">
                  {{ row.secondary }}
                </span>
                <span v-if="row.add !== undefined" class="font-mono tabular-nums aui-row-diff">
                  <span class="is-add">+{{ row.add }}</span>
                  <span class="is-del"> −{{ row.del }}</span>
                </span>
              </button>

              <div v-else class="aui-trace-row" :style="{ animationDelay: `${idx * 120}ms` }">
                <template v-if="variant === 'Steps'">
                  <svg
                    v-if="idx < visibleRows.length - 1 || !working"
                    width="14"
                    height="14"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="var(--aui-ink-3)"
                    stroke-width="2.5"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    class="shrink-0"
                  >
                    <path d="M20 6L9 17l-5-5" />
                  </svg>
                  <span v-else class="aui-step-spinner" />
                </template>
                <span
                  class="aui-row-primary"
                  :class="{ 'is-reasoning': variant === 'Reasoning' }"
                >
                  {{ row.primary }}
                </span>
                <span v-if="row.secondary" class="aui-row-secondary" :class="{ 'font-mono': row.mono }">
                  {{ row.secondary }}
                </span>
              </div>
            </template>

            <span v-if="variant === 'Search' && stage >= 3" class="aui-search-more">
              +7 more
            </span>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.aui-thinking-root {
  display: flex;
  width: 100%;
  max-width: 380px;
  flex-direction: column;
  transition: min-height 400ms var(--aui-ease-out-strong);
}

.aui-thinking-trigger {
  margin: 0 -6px;
  display: flex;
  width: fit-content;
  align-items: center;
  gap: 8px;
  border-radius: var(--aui-radius-control);
  padding: 4px 6px;
  transition: background-color 100ms ease;
}

.aui-thinking-trigger:hover {
  background: var(--aui-hover-strong);
}

.aui-thinking-icon {
  display: inline-flex;
  flex-shrink: 0;
  color: var(--aui-ink-3);
  transition: color 200ms ease;
}

.aui-thinking-icon.working {
  color: var(--aui-ink-2);
}

.aui-thinking-status {
  display: contents;
}

.aui-thinking-label {
  font-size: 13px;
  font-weight: 500;
  white-space: nowrap;
}

.aui-thinking-done {
  font-size: 13px;
  font-weight: 500;
  white-space: nowrap;
  color: var(--aui-ink-2);
  animation: aui-fade-in 350ms ease-out both;
}

.aui-thinking-chevron {
  transition: transform 300ms ease;
}

.aui-thinking-chevron.open {
  transform: rotate(180deg);
}

.aui-thinking-collapse {
  display: grid;
  grid-template-rows: 0fr;
  opacity: 0;
  transition:
    grid-template-rows 400ms var(--aui-ease-out-strong),
    opacity 400ms var(--aui-ease-out-strong);
}

.aui-thinking-collapse.open {
  grid-template-rows: 1fr;
  opacity: 1;
}

.aui-thinking-clip {
  overflow: hidden;
}

.aui-thinking-body {
  position: relative;
  margin-top: 4px;
  margin-left: 5px;
  padding-left: 16px;
}

.aui-thinking-rail {
  position: absolute;
  top: -8px;
  left: 3px;
  width: 1px;
  background: var(--aui-line);
  transition: height 500ms var(--aui-ease-out-strong);
}

.aui-thinking-rows {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 4px 0;
}

.aui-thinking-query {
  display: flex;
  height: 24px;
  align-items: center;
  gap: 8px;
  padding: 0 6px;
}

.aui-thinking-query.animated {
  animation: aui-fade-up 300ms var(--aui-ease-out-strong) both;
}

.aui-query-text {
  font-size: 12.5px;
  color: var(--aui-ink-2);
}

.aui-trace-row {
  display: flex;
  min-height: 28px;
  width: 100%;
  align-items: center;
  gap: 8px;
  border-radius: var(--aui-radius-chip);
  padding: 2px 6px;
  text-align: left;
  animation: aui-fade-up 320ms var(--aui-ease-out-strong) both;
}

.aui-trace-row.is-interactive {
  transition: background-color 150ms ease;
}

.aui-trace-row.is-interactive:hover {
  background: var(--aui-hover);
}

.aui-trace-row.selected {
  background: var(--aui-inset);
}

.aui-search-dot {
  display: inline-flex;
  width: 14px;
  height: 14px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: 9999px;
  color: #ffffff;
}

.aui-search-dot.tone-accent {
  background: var(--aui-accent);
}
.aui-search-dot.tone-warning {
  background: var(--aui-warning);
}
.aui-search-dot.tone-success {
  background: var(--aui-success);
}

.aui-step-spinner {
  width: 12px;
  height: 12px;
  flex-shrink: 0;
  border-radius: 9999px;
  border: 1.5px solid var(--aui-line-strong);
  border-top-color: var(--aui-ink-2);
  animation: aui-spin 700ms linear infinite;
}

.aui-row-primary {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 12.5px;
  font-weight: 500;
  color: var(--aui-ink);
}

.aui-row-primary.is-reasoning {
  white-space: normal;
  font-weight: 400;
  line-height: 1.6;
  color: var(--aui-ink-2);
}

.aui-row-secondary {
  flex-shrink: 0;
  font-size: 11.5px;
  color: var(--aui-ink-3);
}

.aui-row-diff {
  flex-shrink: 0;
  font-size: 11px;
}

.aui-row-diff .is-add {
  color: var(--aui-success);
}

.aui-row-diff .is-del {
  color: var(--aui-danger);
}

.aui-search-more {
  padding-left: 6px;
  font-size: 12px;
  color: var(--aui-ink-3);
  animation: aui-fade-in 300ms ease-out both;
}

.shrink-0 {
  flex-shrink: 0;
}
</style>
