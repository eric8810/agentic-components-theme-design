<script lang="ts">
export type ToolDetailLine = { text: string; tone?: "add" };
export type ToolStep = {
  icon: "think" | "write" | "run" | "read";
  label: string;
  chip: string;
  mono: boolean;
  detailMono: boolean;
  detail: ToolDetailLine[];
};
export type ToolDiff = { file: string; add: number; del: number };
export type ToolDiffLine = { text: string; tone: "add" | "del" | "ctx" };

const DEFAULT_STEPS: ToolStep[] = [
  {
    icon: "think",
    label: "Thinking",
    chip: "Planning the churn schedule…",
    mono: false,
    detailMono: false,
    detail: [
      { text: "Weekend demand carries pistachio, so it churns first." },
      { text: "Batch capacity leaves two evening freezer windows." },
    ],
  },
  {
    icon: "write",
    label: "Write 204 lines",
    chip: "ChurnSchedule.tsx",
    mono: true,
    detailMono: true,
    detail: [
      { text: "+ const windows = slots.filter((s) => s.temp <= -12)", tone: "add" },
      { text: '+ return schedule(windows, { hero: "pistachio" })', tone: "add" },
    ],
  },
  {
    icon: "run",
    label: "Rebuild and verify",
    chip: "npm run freeze",
    mono: true,
    detailMono: true,
    detail: [{ text: "✓ built in 1.2s" }, { text: "✓ 34 checks passed" }],
  },
  {
    icon: "read",
    label: "Read image",
    chip: "flavor-chart.png",
    mono: true,
    detailMono: false,
    detail: [
      { text: "1280 × 720 · line chart, three summers." },
      { text: "Mint chip trends up 12% through July." },
    ],
  },
];

const DEFAULT_DIFFS: ToolDiff[] = [
  { file: "flavors.css", add: 13, del: 0 },
  { file: "ChurnSchedule.tsx", add: 74, del: 41 },
  { file: "menu.ts", add: 8, del: 2 },
];

const DEFAULT_DIFF_LINES: Record<string, ToolDiffLine[]> = {
  "flavors.css": [
    { text: ".scoop-card {", tone: "ctx" },
    { text: "  gap: 14px;", tone: "del" },
    { text: "  gap: 12px;", tone: "add" },
    { text: "  container-type: inline-size;", tone: "add" },
    { text: "}", tone: "ctx" },
  ],
  "ChurnSchedule.tsx": [
    { text: "const slots = coldSlots(week);", tone: "ctx" },
    { text: "const windows = slots;", tone: "del" },
    { text: "const windows = slots.filter(", tone: "add" },
    { text: "  (s) => s.temp <= -12,", tone: "add" },
    { text: ");", tone: "add" },
  ],
  "menu.ts": [
    { text: 'export const hero = "mint-chip";', tone: "del" },
    { text: 'export const hero = "pistachio";', tone: "add" },
  ],
};
</script>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";

const STEP_MS = 700;

const props = withDefaults(
  defineProps<{
    steps?: ToolStep[];
    diffs?: ToolDiff[];
    diffLines?: Record<string, ToolDiffLine[]>;
    header?: string;
    moreLabel?: string;
  }>(),
  {
    steps: () => DEFAULT_STEPS,
    diffs: () => DEFAULT_DIFFS,
    diffLines: () => DEFAULT_DIFF_LINES,
    header: "4 tool calls, 2 messages",
    moreLabel: "+2 more",
  },
);

const step = ref(0);
const open = ref(true);
const openRows = ref<Set<string>>(new Set());
const preview = ref<{ file: string; x: number; top?: number; bottom?: number } | null>(null);
let timer: ReturnType<typeof setTimeout> | null = null;

const total = computed(() => props.steps.length + 1);
const visibleSteps = computed(() => props.steps.slice(0, step.value));
const activeDiffMeta = computed(() =>
  preview.value ? props.diffs.find((d) => d.file === preview.value?.file) : null,
);

function scheduleStep() {
  if (step.value >= total.value) return;
  timer = setTimeout(() => {
    step.value += 1;
    scheduleStep();
  }, STEP_MS);
}

onMounted(() => {
  scheduleStep();
});

onUnmounted(() => {
  if (timer) clearTimeout(timer);
});

function toggleRow(label: string) {
  const next = new Set(openRows.value);
  if (next.has(label)) next.delete(label);
  else next.add(label);
  openRows.value = next;
}

function openPreview(file: string, event: Event) {
  const el = (event.currentTarget as HTMLElement).closest("[data-diffchip]");
  if (!el) return;
  const rect = el.getBoundingClientRect();
  const previewHeight = 38 + (props.diffLines[file]?.length ?? 0) * 19;
  const fitsBelow = rect.bottom + 6 + previewHeight <= window.innerHeight - 12;
  preview.value = {
    file,
    x: Math.max(12, Math.min(rect.left, window.innerWidth - 300)),
    ...(fitsBelow
      ? { top: rect.bottom + 6 }
      : { bottom: window.innerHeight - rect.top + 6 }),
  };
}

function closePreview(file: string) {
  if (preview.value?.file === file) preview.value = null;
}
</script>

<template>
  <div class="aui-tc-root">
    <button
      type="button"
      :aria-expanded="open"
      class="aui-tc-header"
      @click="open = !open"
    >
      <svg
        width="12"
        height="12"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="2.2"
        stroke-linecap="round"
        stroke-linejoin="round"
        class="aui-tc-chevron"
        :class="{ collapsed: !open }"
      >
        <path d="M6 9l6 6 6-6" />
      </svg>
      <span class="tabular-nums">{{ header }}</span>
    </button>

    <div class="aui-tc-collapse" :class="{ open }">
      <div class="aui-tc-clip">
        <div class="aui-tc-rows">
          <div
            v-for="row in visibleSteps"
            :key="row.label"
            class="aui-tc-row-wrap"
          >
            <button
              type="button"
              :aria-expanded="openRows.has(row.label)"
              class="aui-tc-row"
              :class="{ 'is-open': openRows.has(row.label) }"
              @click="toggleRow(row.label)"
            >
              <span class="aui-tc-icon-slot">
                <!-- Default icon (hides on hover or open) -->
                <svg
                  v-if="row.icon === 'think'"
                  width="13"
                  height="13"
                  viewBox="0 0 24 24"
                  fill="currentColor"
                  class="aui-tc-glyph"
                >
                  <path d="M12 2l2.4 7.2L22 12l-7.6 2.8L12 22l-2.4-7.2L2 12l7.6-2.8z" />
                </svg>
                <svg
                  v-else-if="row.icon === 'write'"
                  width="13"
                  height="13"
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  stroke-width="2"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                  class="aui-tc-glyph"
                >
                  <path d="M17 3a2.8 2.8 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5z" />
                </svg>
                <svg
                  v-else-if="row.icon === 'run'"
                  width="13"
                  height="13"
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  stroke-width="2"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                  class="aui-tc-glyph"
                >
                  <path d="M4 17l6-5-6-5M12 19h8" />
                </svg>
                <svg
                  v-else
                  width="13"
                  height="13"
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  stroke-width="2"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                  class="aui-tc-glyph"
                >
                  <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" />
                  <path d="M14 2v6h6" />
                </svg>

                <!-- Hover/open chevron swap -->
                <svg
                  width="12"
                  height="12"
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  stroke-width="2.2"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                  class="aui-tc-swap-chevron"
                  :class="{ open: openRows.has(row.label) }"
                >
                  <path d="M6 9l6 6 6-6" />
                </svg>
              </span>

              <span class="aui-tc-label">{{ row.label }}</span>
              <span class="aui-tc-chip" :class="{ 'font-mono': row.mono }">
                {{ row.chip }}
              </span>
            </button>

            <div class="aui-tc-detail-collapse" :class="{ open: openRows.has(row.label) }">
              <div class="aui-tc-detail-clip">
                <div class="aui-tc-detail-list">
                  <span
                    v-for="line in row.detail"
                    :key="line.text"
                    class="aui-tc-detail-line"
                    :class="[{ 'font-mono': row.detailMono }, line.tone === 'add' ? 'is-add' : '']"
                  >
                    {{ line.text }}
                  </span>
                </div>
              </div>
            </div>
          </div>
        </div>

        <!-- File diff chips -->
        <div v-if="step >= total" class="aui-tc-diffs">
          <span
            v-for="(d, i) in diffs"
            :key="d.file"
            data-diffchip
            class="aui-tc-diff-wrap"
            @mouseenter="openPreview(d.file, $event)"
            @mouseleave="closePreview(d.file)"
          >
            <button
              type="button"
              :aria-expanded="preview?.file === d.file"
              :aria-label="`Show diff for ${d.file}`"
              class="aui-tc-diff-chip font-mono"
              :style="{ animationDelay: `${i * 80}ms` }"
              @focus="openPreview(d.file, $event)"
              @blur="closePreview(d.file)"
            >
              <span class="aui-tc-diff-file">{{ d.file }}</span>
              <span class="aui-tc-add tabular-nums">+{{ d.add }}</span>
              <span v-if="d.del > 0" class="aui-tc-del tabular-nums">−{{ d.del }}</span>
            </button>
          </span>

          <button
            type="button"
            class="aui-tc-more font-mono"
            :style="{ animationDelay: `${diffs.length * 80}ms` }"
          >
            {{ moreLabel }}
          </button>
        </div>
      </div>
    </div>

    <!-- Portaled floating diff preview popover -->
    <Teleport to="body">
      <div
        v-if="preview"
        class="aui-tc-popover"
        :style="{
          left: `${preview.x}px`,
          top: preview.top !== undefined ? `${preview.top}px` : undefined,
          bottom: preview.bottom !== undefined ? `${preview.bottom}px` : undefined,
          transformOrigin: preview.top === undefined ? 'bottom left' : 'top left',
        }"
      >
        <div class="aui-tc-pop-head font-mono">
          <span class="aui-tc-pop-file">{{ preview.file }}</span>
          <span v-if="activeDiffMeta" class="tabular-nums shrink-0">
            <span class="aui-tc-add">+{{ activeDiffMeta.add }}</span>
            <span v-if="activeDiffMeta.del > 0" class="aui-tc-del"> −{{ activeDiffMeta.del }}</span>
          </span>
        </div>
        <div class="aui-tc-pop-body font-mono">
          <div
            v-for="(line, idx) in diffLines[preview.file] ?? []"
            :key="idx"
            class="aui-tc-pop-line"
            :class="`tone-${line.tone}`"
          >
            <span class="aui-tc-pop-sign">
              {{ line.tone === "add" ? "+" : line.tone === "del" ? "−" : " " }}
            </span>
            <span class="aui-tc-pop-text">{{ line.text }}</span>
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>

<style scoped>
.aui-tc-root {
  min-height: 220px;
  width: 100%;
  max-width: 320px;
  padding-bottom: 4px;
}

.aui-tc-header {
  margin: 0 -6px;
  display: flex;
  width: fit-content;
  align-items: center;
  gap: 6px;
  border-radius: var(--aui-radius-control);
  padding: 4px 6px;
  font-size: 12.5px;
  color: var(--aui-ink-2);
  transition: background-color 100ms ease;
}

.aui-tc-header:hover {
  background: var(--aui-hover-strong);
}

.aui-tc-chevron {
  transition: transform 200ms ease;
}

.aui-tc-chevron.collapsed {
  transform: rotate(-90deg);
}

.aui-tc-collapse {
  display: grid;
  grid-template-rows: 0fr;
  opacity: 0;
  transition:
    grid-template-rows 300ms var(--aui-ease-out-strong),
    opacity 300ms var(--aui-ease-out-strong);
}

.aui-tc-collapse.open {
  grid-template-rows: 1fr;
  opacity: 1;
}

.aui-tc-clip {
  margin: 0 -4px;
  overflow: hidden;
  padding: 0 6px 4px;
}

.aui-tc-rows {
  margin-top: 6px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.aui-tc-row-wrap {
  animation: aui-fade-up 300ms var(--aui-ease-out-strong) both;
}

.aui-tc-row {
  margin: 0 -3px;
  display: flex;
  height: 28px;
  width: calc(100% + 6px);
  min-width: 0;
  align-items: center;
  gap: 8px;
  border-radius: var(--aui-radius-control);
  padding: 0 3px;
  text-align: left;
  transition: background-color 100ms ease;
}

.aui-tc-row:hover {
  background: var(--aui-hover-strong);
}

.aui-tc-icon-slot {
  position: relative;
  display: flex;
  width: 16px;
  height: 16px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  color: var(--aui-ink-3);
}

.aui-tc-glyph {
  transition: opacity 100ms ease;
}

.aui-tc-swap-chevron {
  position: absolute;
  opacity: 0;
  transform: rotate(-90deg);
  transition: opacity 150ms ease, transform 150ms ease;
}

.aui-tc-row:hover .aui-tc-glyph,
.aui-tc-row.is-open .aui-tc-glyph {
  opacity: 0;
}

.aui-tc-row:hover .aui-tc-swap-chevron,
.aui-tc-row.is-open .aui-tc-swap-chevron {
  opacity: 1;
}

.aui-tc-swap-chevron.open {
  transform: rotate(0deg);
}

.aui-tc-label {
  flex-shrink: 0;
  font-size: 12.5px;
  font-weight: 500;
  color: var(--aui-ink);
}

.aui-tc-chip {
  display: inline-flex;
  height: 22px;
  min-width: 0;
  flex: 1;
  align-items: center;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  border-radius: var(--aui-radius-chip);
  background: var(--aui-field);
  padding: 0 6px;
  font-size: 11.5px;
  color: var(--aui-ink-2);
  box-shadow: var(--aui-shadow-hairline);
  transition: background-color 100ms ease;
}

.aui-tc-chip:hover {
  background: var(--aui-hover-strong);
}

.aui-tc-detail-collapse {
  display: grid;
  grid-template-rows: 0fr;
  opacity: 0;
  transition:
    grid-template-rows 300ms var(--aui-ease-out-strong),
    opacity 300ms var(--aui-ease-out-strong);
}

.aui-tc-detail-collapse.open {
  grid-template-rows: 1fr;
  opacity: 1;
}

.aui-tc-detail-clip {
  min-height: 0;
  overflow: hidden;
}

.aui-tc-detail-list {
  margin: 2px 0 4px 8px;
  display: flex;
  flex-direction: column;
  gap: 2px;
  border-left: 1px solid var(--aui-line);
  padding: 2px 0 2px 14px;
}

.aui-tc-detail-line {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 11.5px;
  line-height: 1.6;
  color: var(--aui-ink-2);
}

.aui-tc-detail-line.is-add {
  color: var(--aui-success);
}

.aui-tc-diffs {
  margin-top: 10px;
  display: flex;
  max-width: 100%;
  flex-wrap: wrap;
  gap: 6px;
  border-top: 1px solid var(--aui-line);
  padding-top: 10px;
}

.aui-tc-diff-wrap {
  position: relative;
}

.aui-tc-diff-chip {
  display: inline-flex;
  height: 28px;
  max-width: 100%;
  align-items: center;
  gap: 8px;
  border-radius: var(--aui-radius-chip);
  background: var(--aui-surface);
  padding: 0 8px;
  font-size: 11.5px;
  color: var(--aui-ink);
  box-shadow: var(--aui-shadow-btn);
  transition: background-color 100ms ease;
  animation: aui-pop-in 250ms var(--aui-ease-out-strong) both;
}

.aui-tc-diff-chip:hover {
  background: var(--aui-hover);
}

.aui-tc-diff-file {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.aui-tc-add {
  flex-shrink: 0;
  color: var(--aui-success);
}

.aui-tc-del {
  flex-shrink: 0;
  color: var(--aui-danger);
}

.aui-tc-more {
  display: inline-flex;
  height: 28px;
  align-items: center;
  border-radius: var(--aui-radius-chip);
  padding: 0 6px;
  font-size: 11.5px;
  color: var(--aui-ink-3);
  text-decoration: underline;
  text-decoration-color: transparent;
  text-underline-offset: 2px;
  transition: color 100ms ease, text-decoration-color 100ms ease;
  animation: aui-fade-in 300ms ease-out both;
}

.aui-tc-more:hover {
  color: var(--aui-ink-2);
  text-decoration-color: currentColor;
}

.aui-tc-popover {
  position: fixed;
  z-index: 50;
  width: 288px;
  overflow: hidden;
  border-radius: var(--aui-radius-card);
  background: var(--aui-surface);
  box-shadow: var(--aui-shadow-overlay);
  animation: aui-pop-in 160ms var(--aui-ease-out-strong) both;
}

.aui-tc-pop-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  border-bottom: 1px solid var(--aui-line);
  padding: 6px 10px;
  font-size: 11px;
}

.aui-tc-pop-file {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--aui-ink-2);
}

.aui-tc-pop-body {
  padding: 4px 0;
  font-size: 11px;
  line-height: 1.8;
}

.aui-tc-pop-line {
  display: flex;
  gap: 8px;
  padding: 0 10px;
  white-space: pre;
}

.aui-tc-pop-line.tone-add {
  background: var(--aui-success-tint);
  color: var(--aui-success);
}

.aui-tc-pop-line.tone-del {
  background: var(--aui-danger-tint);
  color: var(--aui-danger);
}

.aui-tc-pop-line.tone-ctx {
  color: var(--aui-ink-2);
}

.aui-tc-pop-sign {
  width: 12px;
  flex-shrink: 0;
  user-select: none;
}

.aui-tc-pop-text {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.shrink-0 {
  flex-shrink: 0;
}
</style>
