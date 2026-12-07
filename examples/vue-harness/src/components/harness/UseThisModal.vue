<script setup lang="ts">
import { onUnmounted, ref, watch } from "vue";

const REPO_URL = "https://github.com/slev12397/beautiful-ui";
const CLONE_CMD = `git clone ${REPO_URL}.git`;

const AGENT_PROMPT = `Add the Beautiful UI agent harness to my app.

Source (MIT, Vue 3 + TypeScript + Vite / single-source AUI tokens): ${REPO_URL}

1. Copy the primitives and harness shell into my project:
   - components/primitives/*: the 15 UI primitives (thinking state, streaming
     text, approvals, tool chips, records/diff tables, prompt bar, etc.)
   - components/harness/* & App.vue: the chat + spreadsheet shell
   - design tokens in theme/tokens.gen.css (:root and .dark OKLCH tokens)
   - fonts: Inter + JetBrains Mono

2. Wire the harness to MY agent: replace the demo SCENARIOS in
   src/data/scenarios.ts with calls to my backend. Keep the primitives as the
   rendering layer for my agent's thinking, streaming, tool calls, and
   approvals.

3. Keep the design system intact: the tokens, the radii (chip 6 / control 8 /
   card 10 / window 14), hairline borders, and restrained shadows.

Before writing any code, ask me for my stack and how my agent's API works.`;

const props = defineProps<{
  open: boolean;
}>();

const emit = defineEmits<{
  close: [];
}>();

const copiedPrompt = ref(false);
const copiedClone = ref(false);

function copyText(text: string, target: "prompt" | "clone") {
  navigator.clipboard?.writeText(text).catch(() => {});
  if (target === "prompt") {
    copiedPrompt.value = true;
    setTimeout(() => {
      copiedPrompt.value = false;
    }, 1800);
  } else {
    copiedClone.value = true;
    setTimeout(() => {
      copiedClone.value = false;
    }, 1800);
  }
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === "Escape") emit("close");
}

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      document.addEventListener("keydown", onKeydown);
      document.body.style.overflow = "hidden";
    } else {
      document.removeEventListener("keydown", onKeydown);
      document.body.style.overflow = "";
    }
  },
);

onUnmounted(() => {
  document.removeEventListener("keydown", onKeydown);
  document.body.style.overflow = "";
});
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="aui-modal-overlay"
      role="dialog"
      aria-modal="true"
      aria-label="Fork this harness"
    >
      <div class="aui-modal-backdrop" @click="emit('close')" />
      <div class="aui-modal-card">
        <div class="aui-modal-head">
          <div class="min-w-0">
            <h2 class="aui-modal-title">Fork this harness</h2>
            <p class="aui-modal-desc">
              This whole harness is open source. Hand these instructions to your coding agent
              to drop it into your product.
            </p>
          </div>
          <button
            type="button"
            aria-label="Close"
            class="aui-modal-close"
            @click="emit('close')"
          >
            <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true">
              <path d="M18 6L6 18M6 6l12 12" />
            </svg>
          </button>
        </div>

        <div class="aui-modal-body">
          <div class="aui-modal-label">Give this to your agent</div>

          <div class="aui-modal-pre-box">
            <pre class="aui-modal-pre">{{ AGENT_PROMPT }}</pre>
          </div>

          <button
            type="button"
            class="aui-modal-primary-btn"
            @click="copyText(AGENT_PROMPT, 'prompt')"
          >
            <svg v-if="copiedPrompt" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="M20 6L9 17l-5-5" />
            </svg>
            <svg v-else width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <rect x="9" y="9" width="12" height="12" rx="2.5" />
              <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
            </svg>
            <span>{{ copiedPrompt ? "Copied to clipboard" : "Copy instructions" }}</span>
          </button>

          <div class="aui-modal-label is-second">Or clone it yourself</div>

          <div class="aui-modal-clone-row">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="var(--aui-ink-3)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="shrink-0" aria-hidden="true">
              <path d="M4 17l6-6-6-6" />
              <path d="M12 19h8" />
            </svg>
            <code class="font-mono aui-modal-clone-cmd">{{ CLONE_CMD }}</code>
            <button
              type="button"
              aria-label="Copy clone command"
              class="aui-modal-copy-ico"
              :class="{ copied: copiedClone }"
              @click="copyText(CLONE_CMD, 'clone')"
            >
              <svg v-if="copiedClone" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M20 6L9 17l-5-5" />
              </svg>
              <svg v-else width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect x="9" y="9" width="12" height="12" rx="2.5" />
                <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
              </svg>
            </button>
          </div>

          <div class="aui-modal-foot">
            <span class="aui-modal-license">MIT licensed</span>
            <a :href="REPO_URL" target="_blank" rel="noreferrer" class="aui-modal-gh">
              <span>GitHub</span>
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M14 5h5v5" />
                <path d="M19 5l-8 8" />
                <path d="M19 13v4a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2h4" />
              </svg>
            </a>
          </div>
        </div>
      </div>
    </div>
  </Teleport>
</template>

<style scoped>
.aui-modal-overlay {
  position: fixed;
  inset: 0;
  z-index: 70;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 24px;
}

.aui-modal-backdrop {
  position: absolute;
  inset: 0;
  background: rgba(0, 0, 0, 0.3);
  backdrop-filter: blur(2px);
  animation: aui-fade-in 200ms ease-out both;
}

:global(.dark) .aui-modal-backdrop {
  background: rgba(0, 0, 0, 0.55);
}

.aui-modal-card {
  position: relative;
  display: flex;
  max-height: 85vh;
  width: 100%;
  max-width: 520px;
  flex-direction: column;
  overflow: hidden;
  border-radius: var(--aui-radius-window);
  background: var(--aui-surface);
  box-shadow: var(--aui-shadow-overlay);
  animation: aui-pop-in 250ms var(--aui-ease-out-strong) both;
}

.aui-modal-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  padding: 20px 20px 16px;
}

.aui-modal-title {
  font-size: 16px;
  font-weight: 600;
  letter-spacing: -0.01em;
  color: var(--aui-ink);
}

.aui-modal-desc {
  margin-top: 8px;
  font-size: 13px;
  line-height: 1.6;
  color: var(--aui-ink-2);
}

.aui-modal-close {
  margin: -4px -4px 0 0;
  display: flex;
  width: 32px;
  height: 32px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-control);
  color: var(--aui-ink-3);
  transition: background-color 150ms ease, color 150ms ease;
}

.aui-modal-close:hover {
  background: var(--aui-hover);
  color: var(--aui-ink);
}

.aui-modal-body {
  min-height: 0;
  flex: 1;
  overflow-y: auto;
  padding: 0 20px 20px;
}

.aui-modal-label {
  margin-bottom: 8px;
  font-size: 12.5px;
  font-weight: 500;
  color: var(--aui-ink-2);
}

.aui-modal-label.is-second {
  margin-top: 20px;
}

.aui-modal-pre-box {
  overflow: hidden;
  border-radius: var(--aui-radius-card);
  background: var(--aui-inset);
  box-shadow: var(--aui-shadow-hairline);
}

.aui-modal-pre {
  margin: 0;
  max-height: 208px;
  overflow-y: auto;
  padding: 12px 14px;
  font-family: var(--aui-font-sans);
  font-size: 12.5px;
  line-height: 1.6;
  white-space: pre-wrap;
  color: var(--aui-ink-2);
}

.aui-modal-primary-btn {
  margin-top: 10px;
  display: flex;
  height: 36px;
  width: 100%;
  align-items: center;
  justify-content: center;
  gap: 8px;
  border-radius: var(--aui-radius-control);
  background: var(--aui-ink);
  font-size: 13px;
  font-weight: 500;
  color: var(--aui-on-primary);
  box-shadow: var(--aui-shadow-filled-highlight), 0 1px 2px rgba(16, 24, 40, 0.12);
  transition: transform 150ms ease, opacity 150ms ease;
}

.aui-modal-primary-btn:hover {
  opacity: 0.92;
}

.aui-modal-primary-btn:active {
  transform: scale(0.99);
}

.aui-modal-clone-row {
  display: flex;
  align-items: center;
  gap: 8px;
  border-radius: var(--aui-radius-control);
  background: var(--aui-inset);
  padding: 8px 12px;
  box-shadow: var(--aui-shadow-hairline);
}

.aui-modal-clone-cmd {
  min-width: 0;
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 12px;
  color: var(--aui-ink-2);
}

.aui-modal-copy-ico {
  display: flex;
  width: 28px;
  height: 28px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: 7px;
  color: var(--aui-ink-3);
  transition: background-color 150ms ease, color 150ms ease;
}

.aui-modal-copy-ico:hover {
  background: var(--aui-hover);
  color: var(--aui-ink);
}

.aui-modal-copy-ico.copied {
  color: var(--aui-success);
}

.aui-modal-foot {
  margin-top: 16px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  border-top: 1px solid var(--aui-line);
  padding-top: 14px;
}

.aui-modal-license {
  font-size: 12px;
  color: var(--aui-ink-3);
}

.aui-modal-gh {
  display: inline-flex;
  flex-shrink: 0;
  align-items: center;
  gap: 6px;
  border-radius: var(--aui-radius-pill);
  background: var(--aui-field);
  padding: 6px 10px;
  font-size: 12px;
  font-weight: 500;
  color: var(--aui-ink);
  box-shadow: var(--aui-shadow-btn);
  transition: background-color 150ms ease, transform 150ms ease;
}

.aui-modal-gh:hover {
  background: var(--aui-hover);
}

.aui-modal-gh:active {
  transform: scale(0.97);
}

.min-w-0 {
  min-width: 0;
}

.shrink-0 {
  flex-shrink: 0;
}
</style>
