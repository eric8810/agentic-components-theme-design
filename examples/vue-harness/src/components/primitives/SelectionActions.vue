<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import AuiButton from "../atoms/AuiButton.vue";
import AuiShimmer from "../atoms/AuiShimmer.vue";
import AuiStreamText from "../atoms/AuiStreamText.vue";

type Mode = "idle" | "thinking" | "streaming" | "result";

const LEAD = "Pistachio holds the top slot all weekend. ";
const PICKED =
  "Churn it first thing Saturday so the batch has time to firm up before the afternoon rush.";
const REWRITE =
  "Churn pistachio first thing Saturday so the batch has time to fully firm before the afternoon rush.";

type ActionItem = {
  id: string;
  icon: "explain" | "improve" | "shorten" | "tone" | "grammar";
  action?: string;
  busyLabel?: string;
};

const PRIMARY_ACTIONS: ActionItem[] = [
  { id: "Explain", icon: "explain" },
  { id: "Improve", icon: "improve", action: "Improve", busyLabel: "Improving" },
];

const MORE_ACTIONS: ActionItem[] = [
  { id: "Shorten", icon: "shorten", action: "Shorten", busyLabel: "Shortening" },
  { id: "Tone", icon: "tone", action: "Change tone", busyLabel: "Changing tone" },
  { id: "Grammar", icon: "grammar", action: "Fix grammar" },
];

const shown = ref(false);
const mode = ref<Mode>("idle");
const action = ref("Improve");
const prompt = ref("");
const typingWidth = ref<number | null>(null);
const expanded = ref(false);
const anchor = ref({ x: 0, y: 0 });
const positioned = ref(false);

const hostRef = ref<HTMLElement | null>(null);
const selectionRef = ref<HTMLElement | null>(null);
const barRef = ref<HTMLElement | null>(null);
const contentRef = ref<HTMLElement | null>(null);

let showTimer: ReturnType<typeof setTimeout> | null = null;
let thinkTimer: ReturnType<typeof setTimeout> | null = null;
let frameId: number | null = null;
let hostObserver: ResizeObserver | null = null;
let contentObserver: ResizeObserver | null = null;
let lastWidth = 0;
let previousMode: Mode = "idle";
let widthAnimation: Animation | null = null;

function place() {
  if (frameId !== null) cancelAnimationFrame(frameId);
  frameId = requestAnimationFrame(() => {
    const host = hostRef.value;
    const selection = selectionRef.value;
    if (!host || !selection) return;
    const bounds = selection.getBoundingClientRect();
    const lines = Array.from(selection.getClientRects());
    const lastLine = lines[lines.length - 1];
    if (!lastLine) return;

    const hostBounds = host.getBoundingClientRect();
    const next = {
      x: Math.round(bounds.left - hostBounds.left + bounds.width / 2),
      y: Math.round(lastLine.bottom - hostBounds.top + 8),
    };
    if (anchor.value.x !== next.x || anchor.value.y !== next.y) {
      anchor.value = next;
    }
    positioned.value = true;
  });
}

onMounted(() => {
  showTimer = setTimeout(() => {
    shown.value = true;
  }, 280);

  place();
  if (hostRef.value) {
    hostObserver = new ResizeObserver(place);
    hostObserver.observe(hostRef.value);
  }
  if (contentRef.value) {
    contentObserver = new ResizeObserver(() => {
      if (widthAnimation?.playState === "running") return;
      if (contentRef.value) {
        lastWidth = Math.ceil(contentRef.value.getBoundingClientRect().width) + 8;
      }
    });
    contentObserver.observe(contentRef.value);
  }
  window.addEventListener("resize", place);
});

onUnmounted(() => {
  if (showTimer) clearTimeout(showTimer);
  if (thinkTimer) clearTimeout(thinkTimer);
  if (frameId !== null) cancelAnimationFrame(frameId);
  hostObserver?.disconnect();
  contentObserver?.disconnect();
  widthAnimation?.cancel();
  window.removeEventListener("resize", place);
});

watch(mode, async (nextMode) => {
  if (thinkTimer) {
    clearTimeout(thinkTimer);
    thinkTimer = null;
  }
  if (nextMode === "thinking") {
    thinkTimer = setTimeout(() => {
      mode.value = "streaming";
    }, 700);
  }

  await nextTick();
  place();

  const bar = barRef.value;
  const content = contentRef.value;
  if (!bar || !content) return;

  const nextWidth = Math.ceil(content.getBoundingClientRect().width) + 8;
  const prevWidth = lastWidth || Math.ceil(bar.getBoundingClientRect().width);

  if (previousMode !== nextMode && Math.abs(nextWidth - prevWidth) > 1) {
    widthAnimation?.cancel();
    const anim = bar.animate(
      [{ width: `${prevWidth}px` }, { width: `${nextWidth}px` }],
      { duration: 320, easing: "cubic-bezier(0.23,1,0.32,1)" },
    );
    widthAnimation = anim;
    anim.onfinish = () => {
      lastWidth = nextWidth;
      widthAnimation = null;
    };
  } else {
    lastWidth = nextWidth;
  }
  previousMode = nextMode;
});

function run(nextAction: string) {
  action.value = nextAction;
  expanded.value = false;
  mode.value = "thinking";
}

function reset() {
  expanded.value = false;
  prompt.value = "";
  typingWidth.value = null;
  action.value = "Improve";
  mode.value = "idle";
}

function onPromptInput(event: Event) {
  const next = (event.target as HTMLInputElement).value;
  if (!prompt.value.trim() && next.trim()) {
    typingWidth.value = Math.ceil(barRef.value?.getBoundingClientRect().width ?? 0);
  } else if (!next.trim()) {
    typingWidth.value = null;
  }
  prompt.value = next;
}

const busy = computed(() => mode.value === "thinking" || mode.value === "streaming");
const visible = computed(() => shown.value && positioned.value);
const hasPrompt = computed(() => prompt.value.trim().length > 0);
const busyLabel = computed(() => {
  const found = [...PRIMARY_ACTIONS, ...MORE_ACTIONS].find((i) => i.action === action.value);
  return found?.busyLabel ?? "Editing";
});
</script>

<template>
  <div class="aui-sel-wrap">
    <div ref="hostRef" class="aui-sel-host">
      <p class="aui-sel-prose">
        {{ LEAD }}<span ref="selectionRef" class="aui-sel-highlight">
          <template v-if="mode === 'idle' || mode === 'thinking'">{{ PICKED }}</template>
          <AuiStreamText
            v-else-if="mode === 'streaming'"
            :text="REWRITE"
            @progress="place"
            @done="mode = 'result'"
          />
          <template v-else>{{ REWRITE }}</template>
        </span>
      </p>

      <div
        class="aui-sel-anchor"
        :class="{ visible }"
        :style="{
          transform: `translate3d(${anchor.x}px, ${anchor.y}px, 0) translateX(-50%)`,
        }"
      >
        <div
          ref="barRef"
          class="aui-sel-bar"
          :class="{ pop: visible }"
          :style="{
            width: mode === 'idle' && hasPrompt && typingWidth ? `${typingWidth}px` : undefined,
          }"
        >
          <div
            ref="contentRef"
            class="aui-sel-content"
            :style="{
              width: mode === 'idle' && hasPrompt && typingWidth ? `${typingWidth - 8}px` : undefined,
            }"
          >
            <!-- Thinking / Streaming state -->
            <span v-if="busy" class="aui-sel-busy">
              <span class="aui-sel-spinner" />
              <AuiShimmer v-if="mode === 'thinking'">{{ busyLabel }}…</AuiShimmer>
              <span v-else>{{ busyLabel }}…</span>
            </span>

            <!-- Result state -->
            <template v-else-if="mode === 'result'">
              <button type="button" class="aui-sel-keep" @click="reset">
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                  <path d="M20 6L9 17l-5-5" />
                </svg>
                Keep
              </button>
              <AuiButton variant="quiet" size="xs" @click="reset">
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                  <path d="M18 6L6 18M6 6l12 12" />
                </svg>
                Discard
              </AuiButton>
              <span class="aui-sel-sep" />
              <button
                type="button"
                aria-label="Try again"
                class="aui-sel-retry"
                @click="run(action)"
              >
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                  <path d="M21 12a9 9 0 1 1-2.64-6.36M21 3v6h-6" />
                </svg>
              </button>
            </template>

            <!-- Idle state -->
            <template v-else>
              <div
                class="aui-sel-input-wrap"
                :style="{
                  maxWidth: expanded
                    ? '0px'
                    : hasPrompt && typingWidth
                      ? `${typingWidth - 40}px`
                      : '145px',
                  opacity: expanded ? 0 : 1,
                  transform: expanded ? 'translateX(-8px)' : 'translateX(0)',
                }"
              >
                <form
                  class="aui-sel-form"
                  :style="{ width: hasPrompt && typingWidth ? `${typingWidth - 40}px` : '145px' }"
                  @submit.prevent="run(prompt.trim() || 'Improve')"
                >
                  <input
                    :value="prompt"
                    aria-label="Describe edits"
                    placeholder="Describe edits"
                    class="aui-sel-input"
                    @input="onPromptInput"
                  />
                </form>
              </div>

              <div
                class="aui-sel-actions-wrap"
                :style="{
                  maxWidth: hasPrompt ? '0px' : expanded ? '462px' : '224px',
                  opacity: hasPrompt ? 0 : 1,
                  transform: hasPrompt ? 'translateX(-8px)' : 'translateX(0)',
                }"
              >
                <span v-if="!expanded" class="aui-sel-sep is-strong" />
                <AuiButton
                  v-for="item in PRIMARY_ACTIONS"
                  :key="item.id"
                  variant="quiet"
                  size="xs"
                  @click="item.action && run(item.action)"
                >
                  <svg v-if="item.icon === 'explain'" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M21 11.5a8.38 8.38 0 0 1-.9 3.8 8.5 8.5 0 0 1-7.6 4.7 8.38 8.38 0 0 1-3.8-.9L3 21l1.9-5.7a8.38 8.38 0 0 1-.9-3.8 8.5 8.5 0 0 1 4.7-7.6 8.38 8.38 0 0 1 3.8-.9h.5a8.48 8.48 0 0 1 8 8v.5z" />
                    <path d="M9.5 9.5a2.5 2.5 0 0 1 4.8.8c0 1.4-2.3 1.9-2.3 3.2" />
                    <circle cx="12" cy="16.5" r="0.6" fill="currentColor" />
                  </svg>
                  <svg v-else width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M12 3l1.8 5.4L19.2 10l-5.4 1.8L12 17.2l-1.8-5.4L4.8 10l5.4-1.8z" />
                  </svg>
                  {{ item.id }}
                </AuiButton>

                <div
                  class="aui-sel-more-wrap"
                  :style="{
                    maxWidth: expanded ? '262px' : '0px',
                    opacity: expanded ? 1 : 0,
                    marginLeft: expanded ? '2px' : '0px',
                  }"
                >
                  <AuiButton
                    v-for="item in MORE_ACTIONS"
                    :key="item.id"
                    variant="quiet"
                    size="xs"
                    @click="item.action && run(item.action)"
                  >
                    <svg v-if="item.icon === 'shorten'" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                      <circle cx="6" cy="6" r="3" />
                      <circle cx="6" cy="18" r="3" />
                      <line x1="20" y1="4" x2="8.12" y2="15.88" />
                      <line x1="14.47" y1="14.48" x2="20" y2="20" />
                      <line x1="8.12" y1="8.12" x2="12" y2="12" />
                    </svg>
                    <svg v-else-if="item.icon === 'tone'" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                      <circle cx="12" cy="12" r="9" />
                      <path d="M8.5 14.5s1.3 1.8 3.5 1.8 3.5-1.8 3.5-1.8" />
                      <circle cx="9.5" cy="9.5" r="0.8" fill="currentColor" />
                      <circle cx="14.5" cy="9.5" r="0.8" fill="currentColor" />
                    </svg>
                    <svg v-else width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                      <rect x="3" y="4" width="18" height="16" rx="2.5" />
                      <path d="M8 9h8M12 9v7" />
                    </svg>
                    {{ item.id }}
                  </AuiButton>
                </div>

                <span class="aui-sel-sep" />
                <button
                  type="button"
                  :aria-label="expanded ? 'Show fewer actions' : 'Show more actions'"
                  :aria-expanded="expanded"
                  class="aui-sel-expand-btn"
                  @click="expanded = !expanded"
                >
                  <span class="aui-sel-expand-icon" :class="{ open: expanded }">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                      <path d="M9 6l6 6-6 6" />
                    </svg>
                  </span>
                </button>
              </div>

              <div
                class="aui-sel-send-wrap"
                :style="{
                  maxWidth: hasPrompt ? '30px' : '0px',
                  opacity: hasPrompt ? 1 : 0,
                  transform: hasPrompt ? 'scale(1)' : 'scale(0.88)',
                }"
              >
                <button
                  type="button"
                  aria-label="Send edit instruction"
                  class="aui-sel-send-btn"
                  @click="run(prompt.trim())"
                >
                  <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M12 19V5M5 12l7-7 7 7" />
                  </svg>
                </button>
              </div>
            </template>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.aui-sel-wrap {
  width: 100%;
  max-width: 460px;
}

.aui-sel-host {
  position: relative;
  user-select: none;
  padding-bottom: 48px;
}

.aui-sel-prose {
  font-size: 13px;
  line-height: 1.6;
  color: var(--aui-ink);
}

.aui-sel-highlight {
  box-decoration-break: clone;
  -webkit-box-decoration-break: clone;
  border-radius: 3px;
  background: color-mix(in srgb, var(--aui-accent) 14%, var(--aui-surface));
  color: var(--aui-ink);
}

:global(.dark) .aui-sel-highlight {
  background: var(--aui-accent-tint);
}

.aui-sel-anchor {
  position: absolute;
  top: 0;
  left: 0;
  z-index: 10;
  opacity: 0;
  pointer-events: none;
  will-change: transform;
  transition:
    transform 320ms var(--aui-ease-in-out-strong),
    opacity 180ms ease-out;
}

.aui-sel-anchor.visible {
  opacity: 1;
  pointer-events: auto;
}

.aui-sel-bar {
  display: flex;
  height: 36px;
  width: fit-content;
  max-width: calc(100vw - 48px);
  align-items: center;
  justify-content: center;
  gap: 2px;
  overflow: hidden;
  border-radius: var(--aui-radius-pill);
  background: var(--aui-surface);
  padding: 4px;
  font-weight: 400;
  color: var(--aui-ink);
  box-shadow: var(--aui-shadow-overlay);
}

.aui-sel-bar.pop {
  animation: aui-pop-in 220ms var(--aui-ease-out-strong) both;
}

.aui-sel-content {
  display: flex;
  width: fit-content;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  gap: 2px;
}

.aui-sel-busy {
  display: inline-flex;
  height: 28px;
  align-items: center;
  gap: 6px;
  white-space: nowrap;
  padding: 0 10px;
  font-size: 12.5px;
  color: var(--aui-ink-2);
}

.aui-sel-spinner {
  width: 12px;
  height: 12px;
  flex-shrink: 0;
  border-radius: 9999px;
  border: 1.5px solid var(--aui-line-strong);
  border-top-color: var(--aui-ink-2);
  animation: aui-spin 700ms linear infinite;
}

.aui-sel-keep {
  display: inline-flex;
  height: 28px;
  flex-shrink: 0;
  align-items: center;
  gap: 4px;
  border-radius: var(--aui-radius-pill);
  background: var(--aui-ink);
  padding: 0 10px;
  font-size: 12.5px;
  color: var(--aui-on-primary);
  box-shadow: var(--aui-shadow-hairline);
  transition: opacity 150ms ease, transform 150ms ease;
}

.aui-sel-keep:hover {
  opacity: 0.9;
}

.aui-sel-keep:active {
  transform: scale(0.96);
}

.aui-sel-sep {
  margin: 0 2px;
  height: 16px;
  width: 1px;
  flex-shrink: 0;
  background: var(--aui-line);
}

.aui-sel-sep.is-strong {
  margin: 0 4px;
  background: var(--aui-line-strong);
}

.aui-sel-retry {
  display: flex;
  width: 28px;
  height: 28px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-pill);
  color: var(--aui-ink-3);
  transition: background-color 150ms ease, color 150ms ease, transform 150ms ease;
}

.aui-sel-retry:hover {
  background: var(--aui-hover-strong);
  color: var(--aui-ink-2);
}

.aui-sel-retry:active {
  transform: scale(0.96);
}

.aui-sel-input-wrap,
.aui-sel-actions-wrap,
.aui-sel-more-wrap,
.aui-sel-send-wrap {
  display: flex;
  min-width: 0;
  align-items: center;
  overflow: hidden;
  transition:
    max-width 400ms var(--aui-ease-out-strong),
    opacity 400ms var(--aui-ease-out-strong),
    transform 400ms var(--aui-ease-out-strong),
    margin-left 400ms var(--aui-ease-out-strong);
}

.aui-sel-actions-wrap,
.aui-sel-more-wrap {
  gap: 2px;
}

.aui-sel-form {
  display: flex;
  height: 28px;
  flex-shrink: 0;
  align-items: center;
  transition: width 400ms var(--aui-ease-out-strong);
}

.aui-sel-input {
  height: 28px;
  width: 100%;
  border: 0;
  background: transparent;
  padding: 0 10px 0 12px;
  font-size: 12.5px;
  color: var(--aui-ink);
}

.aui-sel-input::placeholder {
  color: var(--aui-ink-3);
}

.aui-sel-expand-btn {
  display: flex;
  width: 28px;
  height: 28px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-pill);
  color: var(--aui-ink);
  transition: background-color 200ms ease, transform 150ms ease;
}

.aui-sel-expand-btn:hover {
  background: var(--aui-hover);
}

.aui-sel-expand-btn:active {
  transform: scale(0.96);
}

.aui-sel-expand-icon {
  display: flex;
  transition: transform 400ms var(--aui-ease-out-strong);
}

.aui-sel-expand-icon.open {
  transform: rotate(180deg);
}

.aui-sel-send-btn {
  display: flex;
  width: 28px;
  height: 28px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-pill);
  background: var(--aui-ink);
  color: var(--aui-surface);
  transition: opacity 200ms ease, transform 150ms ease;
}

.aui-sel-send-btn:active {
  transform: scale(0.94);
}
</style>
