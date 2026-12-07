<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, type CSSProperties } from "vue";
import { SUGGESTION_POOL, matchScenario, type ScenarioId } from "../../data/scenarios";
import PromptBar from "../primitives/PromptBar.vue";

const NAME = "Shane";

const HOME_REVEAL_TIMING = {
  hello: 170,
  question: 330,
  prompt: 400,
  recommendations: 550,
};

const HOME_REVEAL = {
  offsetY: 23,
  blur: 17,
  duration: 800,
  easing: "cubic-bezier(0.16, 1, 0.3, 1)",
};

const props = defineProps<{
  offset: number;
}>();

const emit = defineEmits<{
  send: [text: string, id: ScenarioId];
  shuffle: [];
}>();

const stage = ref(0);
let timers: ReturnType<typeof setTimeout>[] = [];

onMounted(() => {
  stage.value = 0;
  timers = [
    setTimeout(() => {
      stage.value = 1;
    }, HOME_REVEAL_TIMING.hello),
    setTimeout(() => {
      stage.value = 2;
    }, HOME_REVEAL_TIMING.question),
    setTimeout(() => {
      stage.value = 3;
    }, HOME_REVEAL_TIMING.prompt),
    setTimeout(() => {
      stage.value = 4;
    }, HOME_REVEAL_TIMING.recommendations),
  ];
});

onUnmounted(() => {
  timers.forEach(clearTimeout);
});

const shown = computed(() =>
  [0, 1, 2].map((i) => SUGGESTION_POOL[(props.offset + i) % SUGGESTION_POOL.length]),
);

function revealStyle(visible: boolean): CSSProperties {
  return {
    opacity: visible ? 1 : 0,
    transform: visible ? "translate3d(0, 0, 0)" : `translate3d(0, ${HOME_REVEAL.offsetY}px, 0)`,
    filter: visible ? "blur(0px)" : `blur(${HOME_REVEAL.blur}px)`,
    transition: ["opacity", "transform", "filter"]
      .map((p) => `${p} ${HOME_REVEAL.duration}ms ${HOME_REVEAL.easing}`)
      .join(", "),
  };
}

function handlePromptSend(text: string) {
  emit("send", text, matchScenario(text));
}
</script>

<template>
  <div class="aui-empty-root">
    <h1 class="aui-empty-heading">
      <span class="home-reveal aui-empty-hello" :style="revealStyle(stage >= 1)">
        Hello {{ NAME }}
      </span>
      <span class="home-reveal aui-empty-question" :style="revealStyle(stage >= 2)">
        What can I help you with?
      </span>
    </h1>

    <div class="home-reveal aui-empty-composer" :style="revealStyle(stage >= 3)">
      <PromptBar
        tall
        placeholder="Ask anything about your creamery ops…"
        @send="handlePromptSend"
      />
    </div>

    <div class="home-reveal aui-empty-suggestions" :style="revealStyle(stage >= 4)">
      <button
        v-for="item in shown"
        :key="item.id"
        type="button"
        class="aui-suggestion-row"
        @click="emit('send', item.label, item.id)"
      >
        <span class="aui-suggestion-icon">
          <!-- appeal: globe -->
          <svg v-if="item.id === 'appeal'" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="12" cy="12" r="9" />
            <path d="M3 12h18M12 3a15 15 0 0 1 0 18M12 3a15 15 0 0 0 0 18" />
          </svg>
          <!-- suppliers: 4 grid squares -->
          <svg v-else-if="item.id === 'suppliers'" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <rect x="3" y="3" width="7" height="7" rx="1.5" />
            <rect x="14" y="3" width="7" height="7" rx="1.5" />
            <rect x="3" y="14" width="7" height="7" rx="1.5" />
            <rect x="14" y="14" width="7" height="7" rx="1.5" />
          </svg>
          <!-- todos: checklist -->
          <svg v-else-if="item.id === 'todos'" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M11 6h9M11 12h9M11 18h9" />
            <path d="M4 6l1.5 1.5L8 5M4 12l1.5 1.5L8 11M4 18l1.5 1.5L8 17" />
          </svg>
          <!-- find-ticket: search -->
          <svg v-else-if="item.id === 'find-ticket'" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="11" cy="11" r="7" />
            <path d="M21 21l-4.3-4.3" />
          </svg>
          <!-- restock: code -->
          <svg v-else-if="item.id === 'restock'" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M8 6l-5 6 5 6M16 6l5 6-5 6" />
          </svg>
          <!-- rewrite: pen -->
          <svg v-else-if="item.id === 'rewrite'" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M12 20h9" />
            <path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z" />
          </svg>
          <!-- workload default -->
          <svg v-else width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <rect x="3" y="4" width="18" height="16" rx="2" />
            <path d="M8 10l2.5 2.5L16 8" />
          </svg>
        </span>
        <span class="aui-suggestion-label">{{ item.label }}</span>
      </button>

      <div class="aui-empty-utils">
        <button type="button" class="aui-empty-util-btn">
          <svg width="15" height="15" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
            <circle cx="5" cy="12" r="1.7" />
            <circle cx="12" cy="12" r="1.7" />
            <circle cx="19" cy="12" r="1.7" />
          </svg>
          <span>Connect your apps for a better experience</span>
          <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M5 12h14M13 6l6 6-6 6" />
          </svg>
        </button>

        <button type="button" class="aui-empty-util-btn" @click="emit('shuffle')">
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M21 12a9 9 0 1 1-2.64-6.36M21 3v6h-6" />
          </svg>
          <span>Shuffle suggestions</span>
        </button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.aui-empty-root {
  margin: 0 auto;
  display: flex;
  min-height: 100%;
  max-width: 720px;
  flex-direction: column;
  justify-content: center;
  padding: 40px 32px;
}

.aui-empty-heading {
  font-size: 26px;
  font-weight: 400;
  letter-spacing: -0.02em;
  line-height: 1.35;
  color: var(--aui-ink);
}

.aui-empty-hello {
  display: block;
  color: var(--aui-ink-3);
}

.aui-empty-question {
  display: block;
}

.aui-empty-composer {
  position: relative;
  margin-top: 28px;
}

.aui-empty-suggestions {
  margin-top: 24px;
  display: flex;
  flex-direction: column;
}

.aui-suggestion-row {
  margin: 0 -8px;
  display: flex;
  align-items: center;
  gap: 12px;
  border-radius: var(--aui-radius-control);
  padding: 10px 8px;
  text-align: left;
  font-size: 14px;
  color: var(--aui-ink);
  transition: background-color 150ms ease;
}

.aui-suggestion-row:hover {
  background: var(--aui-hover);
}

.aui-suggestion-icon {
  display: inline-flex;
  flex-shrink: 0;
  color: var(--aui-ink-3);
}

.aui-suggestion-label {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.aui-empty-utils {
  margin-top: 4px;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 20px;
  padding-left: 2px;
  font-size: 13px;
  color: var(--aui-ink-3);
}

.aui-empty-util-btn {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 4px 0;
  transition: color 150ms ease;
}

.aui-empty-util-btn:hover {
  color: var(--aui-ink);
}

@media (max-width: 640px) {
  .aui-empty-root {
    padding: 32px 16px;
  }
}
</style>
