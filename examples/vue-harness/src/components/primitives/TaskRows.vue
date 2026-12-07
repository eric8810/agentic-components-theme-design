<script lang="ts">
export type TaskDetail = { label: string; meta: string };

export type TaskRow = {
  key: string;
  label: string;
  amount: string;
  status: "done" | "running" | "sequence";
  step?: number;
  details: TaskDetail[];
};

const DEFAULT_ROWS: TaskRow[] = [
  {
    key: "verify",
    label: "Verified vendor records",
    amount: "12 suppliers",
    status: "done",
    details: [
      { label: "Matched tax and contact IDs", meta: "12/12" },
      { label: "Flagged stale records", meta: "0" },
    ],
  },
  {
    key: "index",
    label: "Build reorder task list",
    amount: "7 SKUs",
    status: "running",
    step: 2,
    details: [
      { label: "Reading POS export", meta: "3 files" },
      { label: "Scoring stockout risk", meta: "68%" },
    ],
  },
  {
    key: "draft",
    label: "Draft supplier emails",
    amount: "2 messages",
    status: "sequence",
    step: 3,
    details: [
      { label: "Cone supplier follow-up", meta: "draft" },
      { label: "Pistachio reorder note", meta: "draft" },
    ],
  },
];
</script>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";

const props = withDefaults(
  defineProps<{
    variant?: "Capsules" | "List";
    rows?: TaskRow[];
  }>(),
  {
    variant: "Capsules",
    rows: () => DEFAULT_ROWS,
  },
);

const TICKS = [600, 900, 2400, 1400, 2400, 600];
const tick = ref(0);
const manualOpen = ref<Record<string, boolean>>({});
let timer: ReturnType<typeof setTimeout> | null = null;

function advanceTick() {
  if (tick.value >= TICKS.length - 1) return;
  timer = setTimeout(() => {
    tick.value += 1;
    advanceTick();
  }, TICKS[tick.value]);
}

onMounted(() => {
  advanceTick();
});

onUnmounted(() => {
  if (timer) clearTimeout(timer);
});

const seqState = computed<"pending" | "failed" | "done">(() =>
  tick.value < 3 ? "pending" : tick.value === 3 ? "failed" : "done",
);

const isList = computed(() => props.variant === "List");

function isRowOpen(key: string): boolean {
  if (key in manualOpen.value) return manualOpen.value[key];
  return key === "index" && tick.value === 2;
}

function toggleRow(key: string) {
  manualOpen.value = { ...manualOpen.value, [key]: !isRowOpen(key) };
}

const ringSize = 24;
const ringStroke = 2;
const ringR = (ringSize - ringStroke) / 2;
const ringC = 2 * Math.PI * ringR;
</script>

<template>
  <div class="aui-tasks-wrap" :class="{ 'is-list': isList }">
    <div
      v-for="(row, idx) in rows"
      :key="row.key"
      class="aui-task-item"
      :class="{ 'is-list': isList, 'is-open': isRowOpen(row.key) }"
      :style="{ animationDelay: `${idx * 80}ms` }"
    >
      <button
        type="button"
        :aria-expanded="isRowOpen(row.key)"
        class="aui-task-btn"
        @click="toggleRow(row.key)"
      >
        <span class="aui-task-badge-slot">
          <!-- Done badge -->
          <span
            v-if="row.status === 'done' || (row.status === 'sequence' && seqState === 'done')"
            class="aui-badge is-green"
          >
            <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round">
              <path d="M20 6L9 17l-5-5" />
            </svg>
          </span>

          <!-- Failed badge -->
          <span
            v-else-if="row.status === 'sequence' && seqState === 'failed'"
            class="aui-badge is-red"
          >
            <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3.5" stroke-linecap="round">
              <path d="M18 6L6 18M6 6l12 12" />
            </svg>
          </span>

          <!-- Spinner ring (running or pending) -->
          <span v-else class="aui-ring-wrap">
            <svg
              :width="ringSize"
              :height="ringSize"
              class="aui-ring-svg"
              :class="{ spinning: row.status === 'running' }"
            >
              <circle
                :cx="ringSize / 2"
                :cy="ringSize / 2"
                :r="ringR"
                fill="none"
                stroke="var(--aui-line)"
                :stroke-width="ringStroke"
              />
              <circle
                v-if="row.status === 'running'"
                :cx="ringSize / 2"
                :cy="ringSize / 2"
                :r="ringR"
                fill="none"
                stroke="var(--aui-ink-3)"
                :stroke-width="ringStroke"
                stroke-linecap="round"
                :stroke-dasharray="`${ringC * 0.28} ${ringC * 0.72}`"
              />
            </svg>
            <span class="aui-ring-num tabular-nums">{{ row.step }}</span>
          </span>
        </span>

        <span class="aui-task-label">{{ row.label }}</span>
        <span class="aui-task-amount tabular-nums">{{ row.amount }}</span>

        <!-- Status pill -->
        <span
          v-if="row.status === 'done' || (row.status === 'sequence' && seqState === 'done')"
          class="aui-status-pill is-green"
        >
          Completed
        </span>
        <span
          v-else-if="row.status === 'sequence' && seqState === 'failed'"
          class="aui-status-pill is-red"
        >
          Failed
          <span class="aui-retry-spin">
            <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
              <path d="M21 12a9 9 0 1 1-2.64-6.36M21 3v6h-6" />
            </svg>
          </span>
        </span>

        <span aria-hidden="true" class="aui-task-chevron">
          <svg
            width="15"
            height="15"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2.2"
            stroke-linecap="round"
            stroke-linejoin="round"
            class="aui-chevron-svg"
            :class="{ open: isRowOpen(row.key) }"
          >
            <path d="M6 9l6 6 6-6" />
          </svg>
        </span>
      </button>

      <div class="aui-task-details-collapse" :class="{ open: isRowOpen(row.key) }">
        <div class="aui-task-details-clip">
          <div class="aui-task-details-grid">
            <span aria-hidden="true" class="aui-details-rail" />
            <div class="aui-details-list">
              <div
                v-for="(d, j) in row.details"
                :key="d.label"
                class="aui-detail-row"
                :class="{ visible: isRowOpen(row.key) }"
                :style="{ animationDelay: `${120 + j * 100}ms` }"
              >
                <span class="aui-detail-label">{{ d.label }}</span>
                <span class="font-mono tabular-nums aui-detail-meta">{{ d.meta }}</span>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.aui-tasks-wrap {
  display: flex;
  width: 100%;
  max-width: 440px;
  min-height: 196px;
  flex-direction: column;
  gap: 8px;
}

.aui-tasks-wrap.is-list {
  min-height: 0;
  gap: 0;
  align-self: flex-start;
  overflow: hidden;
  border-radius: var(--aui-radius-card);
  background: var(--aui-surface);
  box-shadow: var(--aui-shadow-card);
}

.aui-task-item {
  align-self: stretch;
  overflow: hidden;
  border-radius: 22px;
  background: var(--aui-surface);
  box-shadow: var(--aui-shadow-card);
  transition: border-radius 300ms ease, background-color 200ms ease;
  animation: aui-fade-up 450ms var(--aui-ease-out-strong) both;
}

.aui-task-item.is-open {
  border-radius: 14px;
}

.aui-task-item:hover {
  background: var(--aui-inset);
}

.aui-task-item.is-list {
  border-radius: 0;
  background: transparent;
  box-shadow: none;
  border-bottom: 1px solid var(--aui-line);
}

.aui-task-item.is-list:last-child {
  border-bottom: 0;
}

.aui-task-btn {
  display: flex;
  height: 44px;
  width: 100%;
  align-items: center;
  gap: 10px;
  padding: 0 10px;
  text-align: left;
}

.aui-task-badge-slot {
  display: flex;
  width: 24px;
  height: 24px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
}

.aui-badge {
  display: flex;
  width: 22px;
  height: 22px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: 9999px;
  color: #ffffff;
  animation: aui-pop-in 300ms var(--aui-ease-out-strong) both;
}

.aui-badge.is-green {
  background: var(--aui-success);
}

.aui-badge.is-red {
  background: var(--aui-danger);
}

.aui-ring-wrap {
  position: relative;
  display: inline-flex;
  width: 24px;
  height: 24px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
}

.aui-ring-svg {
  position: absolute;
  inset: 0;
}

.aui-ring-svg.spinning {
  animation: aui-spin 1.1s linear infinite;
}

.aui-ring-num {
  position: relative;
  font-size: 10.5px;
  font-weight: 600;
  color: var(--aui-ink);
}

.aui-task-label {
  min-width: 0;
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 13px;
  font-weight: 500;
  color: var(--aui-ink);
}

.aui-task-amount {
  flex-shrink: 0;
  font-size: 12.5px;
  color: var(--aui-ink-2);
}

.aui-status-pill {
  display: inline-flex;
  height: 22px;
  flex-shrink: 0;
  align-items: center;
  gap: 6px;
  border-radius: var(--aui-radius-pill);
  padding: 0 8px;
  font-size: 11.5px;
  font-weight: 500;
  animation: aui-fade-in 200ms ease-out both;
}

.aui-status-pill.is-green {
  background: var(--aui-success-tint);
  color: var(--aui-success);
}

.aui-status-pill.is-red {
  background: var(--aui-danger-tint);
  color: var(--aui-danger);
}

.aui-retry-spin {
  display: inline-flex;
  animation: aui-spin 1.2s linear infinite;
}

.aui-task-chevron {
  margin-left: -8px;
  display: flex;
  width: 28px;
  height: 28px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: 9999px;
  color: var(--aui-ink-3);
}

.aui-chevron-svg {
  transition: transform 300ms ease;
}

.aui-chevron-svg.open {
  transform: rotate(180deg);
}

.aui-task-details-collapse {
  display: grid;
  grid-template-rows: 0fr;
  opacity: 0;
  transition:
    grid-template-rows 300ms var(--aui-ease-out-strong),
    opacity 300ms var(--aui-ease-out-strong);
}

.aui-task-details-collapse.open {
  grid-template-rows: 1fr;
  opacity: 1;
}

.aui-task-details-clip {
  overflow: hidden;
}

.aui-task-details-grid {
  margin-bottom: 10px;
  display: grid;
  grid-template-columns: 24px 1fr;
  gap: 10px;
  padding: 0 10px;
}

.aui-details-rail {
  margin: 0 auto;
  height: 100%;
  width: 1px;
  background: var(--aui-line);
}

.aui-details-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.aui-detail-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.aui-detail-row.visible {
  animation: aui-fade-up 300ms var(--aui-ease-out-strong) both;
}

.aui-detail-label {
  font-size: 12px;
  color: var(--aui-ink-2);
}

.aui-detail-meta {
  font-size: 11.5px;
  color: var(--aui-ink-3);
}
</style>
