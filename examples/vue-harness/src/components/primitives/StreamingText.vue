<script lang="ts">
export type StreamingToken = { text: string; cite?: boolean };
export type StreamingSource = { name: string; domain: string; href: string; image: string };

const SOURCE_IMAGES = {
  scoop:
    "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Crect width='64' height='64' rx='16' fill='%231f7a5f'/%3E%3Cpath d='M20 36c0 7 5.4 12 12 12s12-5 12-12H20Z' fill='%23fff'/%3E%3Ccircle cx='32' cy='25' r='11' fill='%23bff3dd'/%3E%3Cpath d='M24 24c4-7 13-7 17 0' fill='none' stroke='%231f7a5f' stroke-width='4' stroke-linecap='round'/%3E%3C/svg%3E",
  trends:
    "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Crect width='64' height='64' rx='16' fill='%232f6fec'/%3E%3Cpath d='M15 43 27 31l8 7 14-18' fill='none' stroke='%23fff' stroke-width='7' stroke-linecap='round' stroke-linejoin='round'/%3E%3Ccircle cx='49' cy='20' r='5' fill='%23bfe0ff'/%3E%3C/svg%3E",
  market:
    "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Crect width='64' height='64' rx='16' fill='%23e56d24'/%3E%3Cpath d='M17 45V25h8v20h-8Zm11 0V16h8v29h-8Zm11 0V30h8v15h-8Z' fill='%23fff'/%3E%3Cpath d='M16 49h32' stroke='%23ffd6b8' stroke-width='4' stroke-linecap='round'/%3E%3C/svg%3E",
};

const DEFAULT_TOKENS: StreamingToken[] = [
  ..."Pistachio is your fastest-growing flavor — sales are up 23% this month and margins beat vanilla by 8 points."
    .split(" ")
    .map((text) => ({ text })),
  { text: "", cite: true },
  ..."Stone-fruit flavors are trending in the same range.".split(" ").map((text) => ({ text })),
];

const DEFAULT_SOURCES: StreamingSource[] = [
  { name: "Scoop Data", domain: "scoopdata.io", href: "https://scoopdata.io/", image: SOURCE_IMAGES.scoop },
  { name: "Trends Index", domain: "trends.google.com", href: "https://trends.google.com/trends/", image: SOURCE_IMAGES.trends },
  { name: "Market Basket", domain: "marketbasket.io", href: "https://marketbasket.io/", image: SOURCE_IMAGES.market },
];

const DEFAULT_FOLLOW_UPS = [
  "Which flavors sell best in winter",
  "Compare gelato and soft serve margins",
];
</script>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";

const WORD_MS = 55;
const HOLD_MS = 3400;

const props = withDefaults(
  defineProps<{
    content?: StreamingToken[];
    sources?: StreamingSource[];
    followUps?: string[];
    sourcesLabel?: string;
    followUpsLabel?: string;
    loop?: boolean;
    fill?: boolean;
  }>(),
  {
    content: () => DEFAULT_TOKENS,
    sources: () => DEFAULT_SOURCES,
    followUps: () => DEFAULT_FOLLOW_UPS,
    sourcesLabel: "10 sources",
    followUpsLabel: "Follow-ups",
    loop: true,
    fill: false,
  },
);

const emit = defineEmits<{
  done: [];
  followUp: [text: string, index: number];
}>();

const count = ref(0);
const sourcesOpen = ref(false);
const copied = ref(false);
const thumb = ref<"up" | "down" | null>(null);
let timer: ReturnType<typeof setTimeout> | null = null;
let doneEmitted = false;

const done = computed(() => count.value >= props.content.length);
const visibleTokens = computed(() => props.content.slice(0, count.value));

function tick() {
  if (count.value >= props.content.length) {
    if (!props.loop) {
      if (!doneEmitted) {
        doneEmitted = true;
        emit("done");
      }
      return;
    }
    timer = setTimeout(() => {
      count.value = 0;
      tick();
    }, HOLD_MS);
    return;
  }
  timer = setTimeout(() => {
    count.value += 1;
    tick();
  }, WORD_MS);
}

function replay() {
  if (timer) clearTimeout(timer);
  doneEmitted = false;
  count.value = 0;
  tick();
}

function copyText() {
  const plain = props.content
    .filter((t) => !t.cite)
    .map((t) => t.text)
    .join(" ");
  navigator.clipboard?.writeText(plain).catch(() => {});
  copied.value = true;
  setTimeout(() => {
    copied.value = false;
  }, 1400);
}

onMounted(() => {
  tick();
});

onUnmounted(() => {
  if (timer) clearTimeout(timer);
});
</script>

<template>
  <div :class="fill ? 'aui-st-fill' : 'aui-st-measure'">
    <p class="aui-st-prose">
      <template v-for="(token, i) in visibleTokens" :key="i">
        <a
          v-if="token.cite && sources[0]"
          :href="sources[0].href"
          target="_blank"
          rel="noreferrer"
          class="aui-st-cite"
        >
          <img :src="sources[0].image" alt="" class="source-avatar aui-st-cite-img" />
          <span>{{ sources[0].domain }}</span>
        </a>
        <span v-else class="inline">{{ `${token.text} ` }}</span>
      </template>
      <span v-if="!done" class="aui-st-cursor" aria-hidden="true" />
    </p>

    <!-- Action icons row -->
    <div class="aui-st-actions" :class="{ visible: done }">
      <button
        type="button"
        aria-label="Copy response"
        class="aui-st-action-btn"
        :class="{ active: copied }"
        @click="copyText"
      >
        <svg v-if="copied" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="var(--aui-success)" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round">
          <path d="M20 6L9 17l-5-5" />
        </svg>
        <svg v-else width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
          <rect x="9" y="9" width="12" height="12" rx="2.5" />
          <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
        </svg>
      </button>

      <button
        type="button"
        aria-label="Regenerate response"
        class="aui-st-action-btn"
        @click="replay"
      >
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
          <path d="M21 12a9 9 0 1 1-2.64-6.36M21 3v6h-6" />
        </svg>
      </button>

      <button
        type="button"
        aria-label="Helpful"
        :aria-pressed="thumb === 'up'"
        class="aui-st-action-btn"
        :class="{ active: thumb === 'up' }"
        @click="thumb = thumb === 'up' ? null : 'up'"
      >
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
          <path d="M7 10v12M15 5.88L14 10h5.83a2 2 0 0 1 1.92 2.56l-2.33 8A2 2 0 0 1 17.5 22H4a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2h2.76a2 2 0 0 0 1.79-1.11L12 2a3.13 3.13 0 0 1 3 3.88z" />
        </svg>
      </button>

      <button
        type="button"
        aria-label="Not helpful"
        :aria-pressed="thumb === 'down'"
        class="aui-st-action-btn"
        :class="{ active: thumb === 'down' }"
        @click="thumb = thumb === 'down' ? null : 'down'"
      >
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
          <path d="M17 14V2M9 18.12L10 14H4.17a2 2 0 0 1-1.92-2.56l2.33-8A2 2 0 0 1 6.5 2H20a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-2.76a2 2 0 0 0-1.79 1.11L12 22a3.13 3.13 0 0 1-3-3.88z" />
        </svg>
      </button>

      <button
        type="button"
        :aria-expanded="sourcesOpen"
        class="aui-st-sources-btn"
        @click="sourcesOpen = !sourcesOpen"
      >
        <span class="aui-st-avatars">
          <img
            v-for="source in sources"
            :key="source.domain"
            :src="source.image"
            alt=""
            class="source-avatar aui-st-avatar"
          />
        </span>
        <span class="aui-st-sources-label">{{ sourcesLabel }}</span>
      </button>
    </div>

    <!-- Expandable sources drawer -->
    <div class="aui-st-drawer" :class="{ open: done && sourcesOpen }">
      <div class="aui-st-drawer-clip">
        <div class="aui-st-drawer-list">
          <a
            v-for="source in sources"
            :key="source.domain"
            :href="source.href"
            target="_blank"
            rel="noreferrer"
            class="aui-st-source-row"
          >
            <img :src="source.image" alt="" class="source-avatar aui-st-source-icon" />
            <span class="animated-underline">{{ source.name }}</span>
            <span class="font-mono aui-st-source-domain">{{ source.domain }}</span>
          </a>
        </div>
      </div>
    </div>

    <!-- Follow-ups -->
    <div class="aui-st-followups" :class="{ visible: done }">
      <p class="aui-st-followups-title">{{ followUpsLabel }}</p>
      <div class="aui-st-followups-list">
        <button
          v-for="(text, idx) in followUps"
          :key="text"
          type="button"
          class="aui-st-followup-btn"
          :class="{ enter: done }"
          :style="{ animationDelay: `${idx * 90}ms` }"
          @click="emit('followUp', text, idx)"
        >
          <svg
            width="11"
            height="11"
            viewBox="0 0 24 24"
            fill="none"
            stroke="var(--aui-ink-3)"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            class="shrink-0"
          >
            <path d="M9 10l-5 5 5 5" />
            <path d="M20 4v7a4 4 0 0 1-4 4H4" />
          </svg>
          <span>{{ text }}</span>
        </button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.aui-st-fill {
  width: 100%;
}

.aui-st-measure {
  min-height: 248px;
  width: 100%;
  max-width: 380px;
}

.aui-st-prose {
  font-size: 13px;
  line-height: 1.6;
  color: var(--aui-ink);
}

.inline {
  display: inline;
}

.aui-st-cite {
  margin-right: 4px;
  display: inline-flex;
  height: 18px;
  transform: translateY(-1px);
  align-items: center;
  gap: 4px;
  border-radius: 5px;
  background: var(--aui-inset);
  padding: 0 4px 0 3px;
  vertical-align: middle;
  font-family: var(--aui-font-mono);
  font-size: 10.5px;
  color: var(--aui-ink-2);
  box-shadow: var(--aui-shadow-hairline);
  transition: background-color 150ms ease, color 150ms ease;
  animation: aui-pop-in 250ms var(--aui-ease-out-strong) both;
}

.aui-st-cite:hover {
  background: var(--aui-hover);
  color: var(--aui-ink);
}

.aui-st-cite-img {
  width: 12px;
  height: 12px;
  border-radius: 3px;
}

.aui-st-cursor {
  margin-left: 2px;
  display: inline-block;
  height: 12px;
  width: 2px;
  transform: translateY(2px);
  border-radius: 9999px;
  background: var(--aui-ink);
  animation: aui-fade-in 150ms ease-out both;
}

.aui-st-actions {
  margin-top: 8px;
  display: flex;
  align-items: center;
  gap: 2px;
  opacity: 0;
  pointer-events: none;
  transition: opacity 400ms ease;
}

.aui-st-actions.visible {
  opacity: 1;
  pointer-events: auto;
}

.aui-st-action-btn {
  display: flex;
  width: 24px;
  height: 24px;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-chip);
  color: var(--aui-ink-3);
  transition: background-color 100ms ease, color 100ms ease;
}

.aui-st-action-btn:hover,
.aui-st-action-btn.active {
  background: var(--aui-hover-strong);
  color: var(--aui-ink);
}

.aui-st-sources-btn {
  margin-left: 6px;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  border-radius: var(--aui-radius-chip);
  padding: 2px 4px;
  text-align: left;
  transition: background-color 150ms ease;
}

.aui-st-sources-btn:hover {
  background: var(--aui-hover);
}

.aui-st-avatars {
  display: inline-flex;
}

.aui-st-avatar {
  width: 14px;
  height: 14px;
  border-radius: 9999px;
  background: var(--aui-surface);
  box-shadow: 0 0 0 1.5px var(--aui-canvas);
}

.aui-st-avatar + .aui-st-avatar {
  margin-left: -4px;
}

.aui-st-sources-label {
  font-size: 12px;
  color: var(--aui-ink-2);
}

.aui-st-drawer {
  display: grid;
  grid-template-rows: 0fr;
  opacity: 0;
  transition:
    grid-template-rows 300ms var(--aui-ease-out-strong),
    opacity 300ms var(--aui-ease-out-strong);
}

.aui-st-drawer.open {
  grid-template-rows: 1fr;
  opacity: 1;
}

.aui-st-drawer-clip {
  overflow: hidden;
}

.aui-st-drawer-list {
  margin-top: 6px;
  display: flex;
  flex-direction: column;
  border-radius: var(--aui-radius-card);
  background: var(--aui-inset);
  padding: 4px;
  box-shadow: var(--aui-shadow-hairline);
}

.aui-st-source-row {
  display: flex;
  align-items: center;
  gap: 8px;
  border-radius: var(--aui-radius-chip);
  padding: 4px 6px;
  font-size: 12px;
  color: var(--aui-ink-2);
  transition: background-color 150ms ease, color 150ms ease;
}

.aui-st-source-row:hover {
  background: var(--aui-hover);
  color: var(--aui-ink);
}

.aui-st-source-icon {
  width: 16px;
  height: 16px;
  border-radius: 4px;
}

.aui-st-source-domain {
  margin-left: auto;
  font-size: 10.5px;
  color: var(--aui-ink-3);
}

.aui-st-followups {
  margin-top: 10px;
  opacity: 0;
  pointer-events: none;
  transition: opacity 400ms ease;
}

.aui-st-followups.visible {
  opacity: 1;
  pointer-events: auto;
}

.aui-st-followups-title {
  font-size: 12px;
  font-weight: 500;
  color: var(--aui-ink-2);
}

.aui-st-followups-list {
  margin-top: 2px;
  display: flex;
  flex-direction: column;
}

.aui-st-followup-btn {
  margin: 0 -6px;
  display: flex;
  align-items: center;
  gap: 8px;
  border-radius: 7px;
  border-bottom: 1px solid var(--aui-line);
  padding: 6px;
  text-align: left;
  font-size: 12.5px;
  color: var(--aui-ink);
  opacity: 0;
  transition: background-color 100ms ease;
}

.aui-st-followup-btn:last-child {
  border-bottom: 0;
}

.aui-st-followup-btn.enter {
  animation: aui-fade-up 350ms var(--aui-ease-out-strong) both;
}

.aui-st-followup-btn:hover {
  background: var(--aui-hover-strong);
}

.shrink-0 {
  flex-shrink: 0;
}
</style>
