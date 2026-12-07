<script lang="ts">
export type ContextChunk = {
  title: string;
  chars: string;
  body: string;
  source: string;
  badge: string;
  tone: "danger" | "success";
};

const DEFAULT_CHUNKS: ContextChunk[] = [
  {
    title: "Vendor onboarding rule",
    chars: "290 characters",
    body: "Cold-chain certification must be verified before a new dairy can be added to the reorder workflow.",
    source: "Dairy Onboarding SOP.pdf",
    badge: "PDF",
    tone: "danger",
  },
  {
    title: "Seasonal demand row",
    chars: "1,250 characters",
    body: "Q4 velocity table: pistachio +18%, vanilla +6%, rocky road -11%; retire flavors below 40 scoops weekly.",
    source: "Sales Velocity Export.csv",
    badge: "CSV",
    tone: "success",
  },
];
</script>

<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";

withDefaults(
  defineProps<{
    chunks?: ContextChunk[];
    header?: string;
    count?: string;
  }>(),
  {
    chunks: () => DEFAULT_CHUNKS,
    header: "All chunks",
    count: "32",
  },
);

const chipsShown = ref(false);
let timer: ReturnType<typeof setTimeout> | null = null;

onMounted(() => {
  timer = setTimeout(() => {
    chipsShown.value = true;
  }, 700);
});

onUnmounted(() => {
  if (timer) clearTimeout(timer);
});
</script>

<template>
  <div class="aui-ctx-wrap">
    <div class="aui-ctx-header">
      <span class="aui-ctx-title">{{ header }}</span>
      <span class="aui-ctx-count tabular-nums">{{ count }}</span>
    </div>

    <div
      v-for="(chunk, idx) in chunks"
      :key="chunk.title"
      class="aui-card aui-ctx-card"
      :style="{ animationDelay: `${idx * 100}ms` }"
    >
      <div class="aui-card-bar aui-ctx-bar">
        <span class="aui-ctx-name">
          <svg
            width="11"
            height="11"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2.5"
            stroke-linecap="round"
            class="shrink-0"
          >
            <path d="M4 6h16M4 12h16M4 18h10" />
          </svg>
          <span class="truncate">{{ chunk.title }}</span>
        </span>
        <span class="aui-ctx-chars tabular-nums">{{ chunk.chars }}</span>
      </div>

      <p class="aui-ctx-body">{{ chunk.body }}</p>

      <div class="aui-ctx-foot">
        <span
          class="aui-ctx-chip"
          :class="{ shown: chipsShown }"
          :style="{ transitionDelay: `${idx * 80}ms` }"
        >
          <span class="aui-ctx-badge" :class="`is-${chunk.tone}`">{{ chunk.badge }}</span>
          <span>{{ chunk.source }}</span>
          <svg
            width="9"
            height="9"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2.5"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <path d="M7 17L17 7M7 7h10v10" />
          </svg>
        </span>
      </div>
    </div>
  </div>
</template>

<style scoped>
.aui-ctx-wrap {
  display: flex;
  width: 100%;
  max-width: 380px;
  flex-direction: column;
  gap: 8px;
}

.aui-ctx-header {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 0 2px;
  animation: aui-fade-in 400ms ease-out both;
}

.aui-ctx-title {
  font-size: 13px;
  font-weight: 600;
  color: var(--aui-ink);
}

.aui-ctx-count {
  display: inline-flex;
  height: 20px;
  align-items: center;
  border-radius: 6px;
  background: var(--aui-inset);
  padding: 0 6px;
  font-size: 11.5px;
  font-weight: 500;
  color: var(--aui-ink-2);
  box-shadow: var(--aui-shadow-hairline);
}

.aui-ctx-card {
  animation: aui-fade-up 400ms var(--aui-ease-out-strong) both;
}

.aui-ctx-bar {
  display: flex;
  align-items: center;
  gap: 10px;
}

.aui-ctx-name {
  display: flex;
  min-width: 0;
  align-items: center;
  gap: 6px;
  font-size: 13px;
  font-weight: 500;
  color: var(--aui-ink);
}

.truncate {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.shrink-0 {
  flex-shrink: 0;
}

.aui-ctx-chars {
  margin-left: auto;
  flex-shrink: 0;
  font-size: 12px;
  color: var(--aui-ink-3);
}

.aui-ctx-body {
  padding: 8px 12px 4px;
  font-size: 12.5px;
  line-height: 1.6;
  color: var(--aui-ink-2);
}

.aui-ctx-foot {
  padding: 4px 12px 12px;
}

.aui-ctx-chip {
  display: inline-flex;
  height: 24px;
  align-items: center;
  gap: 6px;
  border-radius: var(--aui-radius-pill);
  background: var(--aui-inset);
  padding: 0 8px;
  font-size: 12px;
  font-weight: 500;
  color: var(--aui-ink-2);
  box-shadow: var(--aui-shadow-btn);
  opacity: 0;
  transform: scale(0.95);
  transition:
    opacity 300ms var(--aui-ease-out-strong),
    transform 300ms var(--aui-ease-out-strong),
    background-color 150ms ease;
}

.aui-ctx-chip.shown {
  opacity: 1;
  transform: scale(1);
}

.aui-ctx-chip:hover {
  background: var(--aui-hover);
}

.aui-ctx-badge {
  display: inline-flex;
  width: 14px;
  height: 14px;
  align-items: center;
  justify-content: center;
  border-radius: 4px;
  font-size: 7px;
  font-weight: 700;
  color: #ffffff;
}

.aui-ctx-badge.is-danger {
  background: var(--aui-danger);
}

.aui-ctx-badge.is-success {
  background: var(--aui-success);
}
</style>
