<script setup lang="ts">
import { computed, onUnmounted, ref, watch } from "vue";
import type { CitationSource } from "../../protocol/types";

const props = withDefaults(
  defineProps<{
    text: string;
    streaming?: boolean;
    sources?: CitationSource[];
    followUps?: string[];
  }>(),
  {
    streaming: false,
    sources: () => [],
    followUps: () => [],
  },
);

const emit = defineEmits<{
  followUp: [prompt: string];
  copy: [text: string];
  retry: [];
}>();

const revealed = ref(props.streaming ? 0 : props.text.length);
const sourcesOpen = ref(false);
const copied = ref(false);
const vote = ref<"up" | "down" | null>(null);
let timer: ReturnType<typeof setInterval> | null = null;

function startReveal() {
  if (timer) clearInterval(timer);
  if (!props.streaming) {
    revealed.value = props.text.length;
    return;
  }
  revealed.value = 0;
  timer = setInterval(() => {
    if (revealed.value < props.text.length) {
      const backlog = props.text.length - revealed.value;
      const step = backlog > 60 ? 5 : 2;
      revealed.value = Math.min(props.text.length, revealed.value + step);
    } else if (timer) {
      clearInterval(timer);
      timer = null;
    }
  }, 16);
}

watch(() => [props.text, props.streaming], startReveal, { immediate: true });
onUnmounted(() => {
  if (timer) clearInterval(timer);
});

const isActivelyStreaming = computed(
  () => props.streaming || revealed.value < props.text.length,
);
const shownText = computed(() => props.text.slice(0, revealed.value));
const stablePart = computed(() =>
  isActivelyStreaming.value
    ? shownText.value.slice(0, Math.max(0, shownText.value.length - 6))
    : shownText.value,
);
const tailPart = computed(() =>
  isActivelyStreaming.value ? shownText.value.slice(stablePart.value.length) : "",
);

function handleCopy() {
  navigator.clipboard?.writeText(props.text).catch(() => {});
  copied.value = true;
  emit("copy", props.text);
  setTimeout(() => {
    copied.value = false;
  }, 1400);
}

function toggleVote(next: "up" | "down") {
  vote.value = vote.value === next ? null : next;
}
</script>

<template>
  <div class="aui-streaming">
    <p class="aui-stream-prose">
      <span>{{ stablePart }}</span>
      <span v-if="tailPart" class="aui-stream-tail">{{ tailPart }}</span>
      <span
        v-if="!isActivelyStreaming && sources.length > 0"
        class="aui-inline-cite"
      >
        <span class="aui-cite-dot" :style="{ background: sources[0].color }" />
        <span class="font-mono">{{ sources[0].domain }}</span>
      </span>
      <span
        v-if="isActivelyStreaming"
        aria-hidden="true"
        class="aui-stream-caret is-streaming"
      />
    </p>

    <div class="aui-stream-actions" :class="{ ready: !isActivelyStreaming }">
      <button
        type="button"
        class="aui-mini-action"
        :aria-label="copied ? 'Copied' : 'Copy answer'"
        @click="handleCopy"
      >
        <svg v-if="copied" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="var(--aui-success)" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round">
          <path d="M20 6L9 17l-5-5" />
        </svg>
        <svg v-else width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
          <rect x="9" y="9" width="12" height="12" rx="2.5" />
          <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
        </svg>
      </button>

      <button
        type="button"
        class="aui-mini-action"
        aria-label="Retry response"
        @click="emit('retry')"
      >
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
          <path d="M21 12a9 9 0 1 1-2.64-6.36M21 3v6h-6" />
        </svg>
      </button>

      <button
        type="button"
        class="aui-mini-action"
        :class="{ active: vote === 'up' }"
        aria-label="Good response"
        :aria-pressed="vote === 'up'"
        @click="toggleVote('up')"
      >
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
          <path d="M7 10v12M15 5.88L14 10h5.83a2 2 0 0 1 1.92 2.56l-2.33 8A2 2 0 0 1 17.5 22H4a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2h2.76a2 2 0 0 0 1.79-1.11L12 2a3.13 3.13 0 0 1 3 3.88z" />
        </svg>
      </button>

      <button
        type="button"
        class="aui-mini-action"
        :class="{ active: vote === 'down' }"
        aria-label="Poor response"
        :aria-pressed="vote === 'down'"
        @click="toggleVote('down')"
      >
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
          <path d="M17 14V2M9 18.12L10 14H4.17a2 2 0 0 1-1.92-2.56l2.33-8A2 2 0 0 1 6.5 2H20a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-2.76a2 2 0 0 0-1.79 1.11L12 22a3.13 3.13 0 0 1-3-3.88z" />
        </svg>
      </button>

      <button
        v-if="sources.length > 0"
        type="button"
        class="aui-sources-toggle"
        :aria-expanded="sourcesOpen"
        @click="sourcesOpen = !sourcesOpen"
      >
        <span class="aui-avatar-stack">
          <span
            v-for="s in sources"
            :key="s.id"
            class="aui-source-ball"
            :style="{ background: s.color }"
          />
        </span>
        <span>{{ sources.length }} sources</span>
      </button>
    </div>

    <div v-if="sources.length > 0" class="aui-sources-collapse" :class="{ open: !isActivelyStreaming && sourcesOpen }">
      <div class="aui-sources-clip">
        <div class="aui-sources-drawer">
          <a
            v-for="s in sources"
            :key="s.id"
            :href="s.href"
            target="_blank"
            rel="noreferrer"
            class="aui-source-row"
          >
            <span class="aui-source-badge" :style="{ background: s.color }">
              {{ s.name.charAt(0) }}
            </span>
            <span class="aui-source-name">{{ s.name }}</span>
            <span class="font-mono aui-source-domain">{{ s.domain }}</span>
          </a>
        </div>
      </div>
    </div>

    <div v-if="followUps.length > 0 && !isActivelyStreaming" class="aui-followups">
      <div class="aui-followups-title">Follow-ups</div>
      <button
        v-for="(q, idx) in followUps"
        :key="q"
        type="button"
        class="aui-followup-row"
        :style="{ animationDelay: `${idx * 80}ms` }"
        @click="emit('followUp', q)"
      >
        <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="var(--aui-ink-3)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M9 10l-5 5 5 5" />
          <path d="M20 4v7a4 4 0 0 1-4 4H4" />
        </svg>
        <span>{{ q }}</span>
      </button>
    </div>
  </div>
</template>

<style scoped>
.aui-streaming {
  max-width: 630px;
}
.aui-stream-prose {
  margin: 0;
  font-size: 13.5px;
  line-height: 1.65;
  color: var(--aui-ink);
}
.aui-inline-cite {
  display: inline-flex;
  height: 18px;
  align-items: center;
  gap: 4px;
  margin-left: 5px;
  padding: 0 5px 0 4px;
  border-radius: 5px;
  background: var(--aui-inset);
  color: var(--aui-ink-2);
  font-size: 10.5px;
  vertical-align: middle;
  box-shadow: var(--aui-shadow-hairline);
  animation: aui-pop-in 240ms var(--aui-ease-out-strong) both;
}
.aui-cite-dot {
  width: 8px;
  height: 8px;
  border-radius: 3px;
}
.aui-stream-actions {
  display: flex;
  align-items: center;
  gap: 2px;
  margin-top: 8px;
  opacity: 0;
  pointer-events: none;
  transition: opacity 350ms ease;
}
.aui-stream-actions.ready {
  opacity: 1;
  pointer-events: auto;
}
.aui-mini-action {
  display: inline-flex;
  width: 24px;
  height: 24px;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-chip);
  color: var(--aui-ink-3);
  transition: background-color 100ms ease, color 100ms ease, transform 120ms ease;
}
.aui-mini-action:hover {
  background: var(--aui-hover-strong);
  color: var(--aui-ink-2);
}
.aui-mini-action.active {
  color: var(--aui-ink);
  background: var(--aui-hover);
}
.aui-mini-action:active {
  transform: scale(0.92);
}
.aui-sources-toggle {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  margin-left: 6px;
  padding: 2px 6px;
  border-radius: var(--aui-radius-chip);
  font-size: 12px;
  color: var(--aui-ink-2);
  transition: background-color 150ms ease;
}
.aui-sources-toggle:hover {
  background: var(--aui-hover);
}
.aui-avatar-stack {
  display: inline-flex;
}
.aui-source-ball {
  width: 12px;
  height: 12px;
  border-radius: var(--aui-radius-pill);
  box-shadow: 0 0 0 1.5px var(--aui-page);
}
.aui-source-ball + .aui-source-ball {
  margin-left: -4px;
}
.aui-sources-collapse {
  display: grid;
  grid-template-rows: 0fr;
  opacity: 0;
  transition: grid-template-rows 280ms var(--aui-ease-out-strong), opacity 240ms ease;
}
.aui-sources-collapse.open {
  grid-template-rows: 1fr;
  opacity: 1;
}
.aui-sources-clip {
  overflow: hidden;
}
.aui-sources-drawer {
  margin-top: 6px;
  padding: 4px;
  border-radius: var(--aui-radius-card);
  background: var(--aui-inset);
  box-shadow: var(--aui-shadow-hairline);
  display: flex;
  flex-direction: column;
}
.aui-source-row {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 5px 6px;
  border-radius: var(--aui-radius-chip);
  font-size: 12px;
  color: var(--aui-ink-2);
  text-decoration: none;
  transition: background-color 120ms ease, color 120ms ease;
}
.aui-source-row:hover {
  background: var(--aui-hover);
  color: var(--aui-ink);
}
.aui-source-badge {
  display: inline-flex;
  width: 16px;
  height: 16px;
  align-items: center;
  justify-content: center;
  border-radius: 4px;
  font-size: 9px;
  font-weight: 600;
  color: #fff;
}
.aui-source-domain {
  margin-left: auto;
  font-size: 10.5px;
  color: var(--aui-ink-3);
}
.aui-followups {
  margin-top: 12px;
  display: flex;
  flex-direction: column;
}
.aui-followups-title {
  font-size: 12px;
  font-weight: 500;
  color: var(--aui-ink-2);
  margin-bottom: 2px;
}
.aui-followup-row {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 0 -6px;
  padding: 7px 6px;
  border-bottom: 1px solid var(--aui-line);
  border-radius: 7px;
  text-align: left;
  font-size: 12.5px;
  color: var(--aui-ink);
  animation: aui-fade-up 340ms var(--aui-ease-out-strong) both;
  transition: background-color 100ms ease;
}
.aui-followup-row:hover {
  background: var(--aui-hover-strong);
}
</style>
