<script setup lang="ts">
import { computed, onUnmounted, ref, watch } from "vue";
import AuiButton from "../atoms/AuiButton.vue";

const props = withDefaults(
  defineProps<{
    agentName?: string;
    variant?: "Loading" | "Working";
  }>(),
  {
    agentName: "Agent",
    variant: "Working",
  },
);

const loading = computed(() => props.variant === "Loading");
const open = ref(false);
const recording = ref(false);
const secs = ref(0);
const cursorPos = ref<{ x: number; y: number } | null>(null);

let recTimer: ReturnType<typeof setInterval> | null = null;

watch(recording, (isRec) => {
  if (recTimer) {
    clearInterval(recTimer);
    recTimer = null;
  }
  if (isRec) {
    recTimer = setInterval(() => {
      secs.value += 1;
    }, 1000);
  }
});

function onKeydown(e: KeyboardEvent) {
  if (e.key === "Escape") open.value = false;
}

watch(open, (isOpen) => {
  if (isOpen) {
    document.addEventListener("keydown", onKeydown);
    document.body.style.overflow = "hidden";
  } else {
    document.removeEventListener("keydown", onKeydown);
    document.body.style.overflow = "";
    cursorPos.value = null;
  }
});

onUnmounted(() => {
  if (recTimer) clearInterval(recTimer);
  document.removeEventListener("keydown", onKeydown);
  document.body.style.overflow = "";
});

function startRecording() {
  secs.value = 0;
  recording.value = true;
}

function endRecording() {
  recording.value = false;
  secs.value = 0;
}

const formattedTime = computed(() => {
  const m = Math.floor(secs.value / 60);
  const s = secs.value % 60;
  return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
});

function onMouseMove(event: MouseEvent) {
  const el = event.currentTarget as HTMLElement;
  const r = el.getBoundingClientRect();
  cursorPos.value = { x: event.clientX - r.left, y: event.clientY - r.top };
}

const spinSize = 26;
const spinStroke = 2;
const spinR = (spinSize - spinStroke) / 2;
const spinC = 2 * Math.PI * spinR;
</script>

<template>
  <div class="aui-agent-wrap">
    <!-- Resting card -->
    <div
      class="aui-screen-card"
      :class="{ interactive: !loading }"
      @click="!loading && (open = true)"
    >
      <!-- Loading screen -->
      <div v-if="loading" class="aui-loading-screen">
        <span class="aui-loading-spinner-center">
          <svg :width="spinSize" :height="spinSize" class="aui-loading-svg" aria-hidden="true">
            <circle
              :cx="spinSize / 2"
              :cy="spinSize / 2"
              :r="spinR"
              fill="none"
              stroke="rgba(255,255,255,0.18)"
              :stroke-width="spinStroke"
            />
            <circle
              :cx="spinSize / 2"
              :cy="spinSize / 2"
              :r="spinR"
              fill="none"
              stroke="#ffffff"
              :stroke-width="spinStroke"
              stroke-linecap="round"
              :stroke-dasharray="`${spinC * 0.28} ${spinC * 0.72}`"
            />
          </svg>
        </span>
        <span class="aui-loading-caption">Connecting to agent's screen</span>
      </div>

      <!-- Working macOS FauxWindow -->
      <template v-else>
        <div class="aui-screen-inset">
          <div class="aui-faux-window">
            <div class="aui-faux-titlebar">
              <span class="aui-faux-dots">
                <span class="dot-red" />
                <span class="dot-orange" />
                <span class="dot-green" />
              </span>
              <span class="aui-faux-tab">
                <span class="aui-faux-tab-ico" />
                <span class="aui-faux-tab-line" />
              </span>
            </div>
            <div class="aui-faux-toolbar">
              <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M15 18l-6-6 6-6" />
              </svg>
              <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M9 6l6 6-6 6" />
              </svg>
              <span class="aui-faux-url font-mono">cityportal.gov/parking/appeals/A4471902</span>
            </div>
            <div class="aui-faux-body">
              <div class="aui-faux-nav">
                <span class="aui-faux-logo">P</span>
                <span class="aui-faux-pill-line w-12" />
                <span class="aui-faux-btn-pill" />
              </div>
              <div class="aui-faux-search">
                <span class="aui-faux-input" />
                <span class="aui-faux-submit" />
              </div>
              <div v-for="(w, i) in ['40%', '50%', '33%', '42%']" :key="i" class="aui-faux-row">
                <span class="aui-faux-avatar" />
                <span class="aui-faux-lines">
                  <span class="aui-faux-line-strong" :style="{ width: w }" />
                  <span class="aui-faux-line-soft" />
                </span>
              </div>
            </div>
          </div>

          <!-- Static decorative macOS cursor -->
          <svg
            class="aui-drift-cursor"
            width="28"
            height="28"
            viewBox="0 0 24 24"
            fill="#111318"
            stroke="#ffffff"
            stroke-width="1.4"
            stroke-linejoin="round"
            aria-hidden="true"
          >
            <path d="M4.037 4.688a.495.495 0 0 1 .651-.651l16 6.5a.5.5 0 0 1-.063.947l-6.124 1.58a2 2 0 0 0-1.438 1.435l-1.579 6.126a.5.5 0 0 1-.947.063z" />
          </svg>

          <!-- Live REC badge if recording continues after collapsing -->
          <span v-if="recording" class="aui-rec-badge is-floating tabular-nums">
            <span class="aui-rec-dot" />
            REC {{ formattedTime }}
          </span>
        </div>

        <!-- Hover reveal Open pill -->
        <div class="aui-screen-scrim">
          <span class="aui-screen-open-wrap">
            <AuiButton variant="accent" size="sm" @click.stop="open = true">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <polyline points="15 3 21 3 21 9" />
                <polyline points="9 21 3 21 3 15" />
                <line x1="21" y1="3" x2="14" y2="10" />
                <line x1="3" y1="21" x2="10" y2="14" />
              </svg>
              Open
            </AuiButton>
          </span>
        </div>
      </template>
    </div>

    <div class="aui-agent-caption">{{ agentName }}'s screen</div>

    <!-- Portaled Fullscreen Viewer -->
    <Teleport to="body">
      <div
        v-if="open"
        class="aui-viewer-overlay"
        role="dialog"
        aria-modal="true"
        :aria-label="`${agentName}'s screen`"
      >
        <div class="aui-viewer-backdrop" @click="open = false" />
        <div class="aui-viewer-shell">
          <div class="aui-viewer-bar">
            <div class="aui-viewer-title-group">
              <span class="aui-viewer-name">{{ agentName }}</span>
              <span v-if="recording" class="aui-rec-badge tabular-nums">
                <span class="aui-rec-dot" />
                {{ formattedTime }}
              </span>
            </div>

            <div class="aui-viewer-controls">
              <button v-if="recording" type="button" class="aui-end-rec-btn" @click="endRecording">
                <span class="aui-end-square" />
                End
              </button>
              <AuiButton v-else variant="secondary" size="sm" @click="startRecording">
                <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                  <circle cx="12" cy="12" r="9" />
                  <circle cx="12" cy="12" r="3.5" fill="currentColor" stroke="none" />
                </svg>
                Teach a task
              </AuiButton>

              <button
                type="button"
                aria-label="Collapse"
                class="aui-icon-btn"
                @click="open = false"
              >
                <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                  <polyline points="4 14 10 14 10 20" />
                  <polyline points="20 10 14 10 14 4" />
                  <line x1="14" y1="10" x2="21" y2="3" />
                  <line x1="3" y1="21" x2="10" y2="14" />
                </svg>
              </button>
            </div>
          </div>

          <div
            class="aui-viewer-stage"
            @mousemove="onMouseMove"
            @mouseleave="cursorPos = null"
          >
            <div class="aui-viewer-canvas">
              <div v-if="loading" class="aui-loading-screen">
                <span class="aui-loading-spinner-center">
                  <svg :width="spinSize" :height="spinSize" class="aui-loading-svg" aria-hidden="true">
                    <circle :cx="spinSize / 2" :cy="spinSize / 2" :r="spinR" fill="none" stroke="rgba(255,255,255,0.18)" :stroke-width="spinStroke" />
                    <circle :cx="spinSize / 2" :cy="spinSize / 2" :r="spinR" fill="none" stroke="#ffffff" :stroke-width="spinStroke" stroke-linecap="round" :stroke-dasharray="`${spinC * 0.28} ${spinC * 0.72}`" />
                  </svg>
                </span>
                <span class="aui-loading-caption">Connecting to agent's screen</span>
              </div>

              <!-- High-detail expanded FauxWindow -->
              <div v-else class="aui-faux-window is-large">
                <div class="aui-faux-titlebar is-large">
                  <span class="aui-faux-dots is-large">
                    <span class="dot-red" />
                    <span class="dot-orange" />
                    <span class="dot-green" />
                  </span>
                  <span class="aui-faux-tab is-large">
                    <span class="aui-faux-tab-ico" />
                    <span class="aui-faux-tab-title">City Parking Portal · Citation #A4471902</span>
                  </span>
                </div>
                <div class="aui-faux-toolbar is-large">
                  <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M15 18l-6-6 6-6" />
                  </svg>
                  <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M9 6l6 6-6 6" />
                  </svg>
                  <span class="aui-faux-url is-large font-mono">https://cityportal.gov/parking/appeals/A4471902</span>
                </div>
                <div class="aui-faux-body is-large">
                  <div class="aui-faux-portal-head">
                    <span class="aui-faux-logo is-large">P</span>
                    <div>
                      <div class="aui-portal-h1">Municipal Citation Appeal</div>
                      <div class="aui-portal-sub">Citation #A4471902 · Curb Zone B-14 · Resident Permit Verified</div>
                    </div>
                    <span class="aui-portal-badge">Confirmation PA-6621</span>
                  </div>

                  <div class="aui-portal-card">
                    <div class="aui-portal-field">
                      <span class="aui-portal-label">Violation Reason</span>
                      <span class="aui-portal-val">Obscured signage — tree branch covering 2-hour curb limit</span>
                    </div>
                    <div class="aui-portal-field">
                      <span class="aui-portal-label">Attached Evidence</span>
                      <span class="aui-portal-chips">
                        <span class="aui-portal-chip font-mono">curb-sign-north.jpg</span>
                        <span class="aui-portal-chip font-mono">curb-sign-wide.jpg</span>
                        <span class="aui-portal-chip font-mono">resident-permit-2026.pdf</span>
                      </span>
                    </div>
                    <div class="aui-portal-field">
                      <span class="aui-portal-label">Status</span>
                      <span class="aui-portal-status">Submitted for review · Decision within 14 business days</span>
                    </div>
                  </div>
                </div>
              </div>
            </div>

            <!-- Live custom cursor following pointer -->
            <svg
              v-if="!loading && cursorPos"
              class="aui-live-cursor"
              :style="{ left: `${cursorPos.x}px`, top: `${cursorPos.y}px` }"
              width="30"
              height="30"
              viewBox="0 0 24 24"
              fill="#111318"
              stroke="#ffffff"
              stroke-width="1.4"
              stroke-linejoin="round"
              aria-hidden="true"
            >
              <path d="M4.037 4.688a.495.495 0 0 1 .651-.651l16 6.5a.5.5 0 0 1-.063.947l-6.124 1.58a2 2 0 0 0-1.438 1.435l-1.579 6.126a.5.5 0 0 1-.947.063z" />
            </svg>
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>

<style scoped>
.aui-agent-wrap {
  width: 100%;
  max-width: 340px;
}

.aui-screen-card {
  position: relative;
  aspect-ratio: 2964 / 1856;
  overflow: hidden;
  border-radius: var(--aui-radius-window);
  background: var(--aui-inset);
  box-shadow: var(--aui-shadow-card);
  transition: box-shadow 150ms ease;
  animation: aui-fade-up 380ms var(--aui-ease-out-strong) both;
}

.aui-screen-card.interactive {
  cursor: pointer;
}

.aui-screen-card.interactive:hover {
  box-shadow: var(--aui-shadow-raised);
}

.aui-screen-inset {
  position: absolute;
  inset: 0;
  overflow: hidden;
  background: var(--aui-inset);
}

.aui-loading-screen {
  position: absolute;
  inset: 0;
  background: #000000;
}

.aui-loading-spinner-center {
  position: absolute;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
}

.aui-loading-svg {
  display: block;
  animation: aui-spin 1.1s linear infinite;
}

.aui-loading-caption {
  position: absolute;
  left: 0;
  right: 0;
  top: calc(50% + 28px);
  text-align: center;
  font-size: 12.5px;
  font-weight: 500;
  color: rgba(255, 255, 255, 0.7);
}

.aui-faux-window {
  display: flex;
  height: 100%;
  width: 100%;
  flex-direction: column;
  background: var(--aui-surface);
}

.aui-faux-titlebar {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  gap: 6px;
  border-bottom: 1px solid var(--aui-line);
  background: var(--aui-inset);
  padding: 6px 10px;
}

.aui-faux-titlebar.is-large {
  gap: 10px;
  padding: 10px 14px;
}

.aui-faux-dots {
  display: inline-flex;
  align-items: center;
  gap: 4px;
}

.aui-faux-dots span {
  width: 8px;
  height: 8px;
  border-radius: 9999px;
}

.aui-faux-dots.is-large span {
  width: 11px;
  height: 11px;
}

.dot-red {
  background: var(--aui-danger);
}
.dot-orange {
  background: var(--aui-warning);
}
.dot-green {
  background: var(--aui-success);
}

.aui-faux-tab {
  margin-left: 4px;
  display: inline-flex;
  min-width: 0;
  align-items: center;
  gap: 6px;
  border-radius: 6px 6px 0 0;
  background: var(--aui-surface);
  padding: 4px 8px;
  box-shadow: 0 -1px 0 var(--aui-line);
}

.aui-faux-tab.is-large {
  padding: 5px 12px;
}

.aui-faux-tab-ico {
  width: 8px;
  height: 8px;
  flex-shrink: 0;
  border-radius: 3px;
  background: var(--aui-accent-tint);
}

.aui-faux-tab-line {
  height: 6px;
  width: 56px;
  border-radius: 9999px;
  background: var(--aui-line-strong);
}

.aui-faux-tab-title {
  font-size: 12px;
  font-weight: 500;
  color: var(--aui-ink-2);
}

.aui-faux-toolbar {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  gap: 8px;
  border-bottom: 1px solid var(--aui-line);
  padding: 5px 10px;
  color: var(--aui-ink-3);
}

.aui-faux-toolbar.is-large {
  padding: 8px 14px;
}

.aui-faux-url {
  min-width: 0;
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  border-radius: 9999px;
  background: var(--aui-field);
  padding: 3px 10px;
  font-size: 9px;
  color: var(--aui-ink-3);
}

.aui-faux-url.is-large {
  padding: 5px 12px;
  font-size: 12px;
  color: var(--aui-ink-2);
}

.aui-faux-body {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 9px;
  overflow: hidden;
  padding: 12px;
}

.aui-faux-body.is-large {
  gap: 18px;
  padding: 28px 36px;
}

.aui-faux-nav {
  display: flex;
  align-items: center;
  gap: 8px;
}

.aui-faux-logo {
  display: grid;
  width: 16px;
  height: 16px;
  place-items: center;
  border-radius: 4px;
  background: var(--aui-accent-tint);
  font-size: 8px;
  font-weight: 700;
  color: var(--aui-accent);
}

.aui-faux-logo.is-large {
  width: 34px;
  height: 34px;
  border-radius: 8px;
  font-size: 16px;
}

.aui-faux-pill-line {
  height: 6px;
  width: 48px;
  border-radius: 9999px;
  background: var(--aui-line-strong);
}

.aui-faux-btn-pill {
  margin-left: auto;
  height: 14px;
  width: 44px;
  border-radius: 9999px;
  background: var(--aui-inset);
  box-shadow: var(--aui-shadow-btn);
}

.aui-faux-search {
  display: flex;
  align-items: center;
  gap: 8px;
  border-radius: 8px;
  background: var(--aui-inset);
  padding: 7px;
}

.aui-faux-input {
  height: 11px;
  flex: 1;
  border-radius: 9999px;
  background: var(--aui-surface);
  box-shadow: var(--aui-shadow-hairline);
}

.aui-faux-submit {
  height: 11px;
  width: 34px;
  border-radius: 9999px;
  background: var(--aui-accent);
}

.aui-faux-row {
  display: flex;
  align-items: center;
  gap: 10px;
}

.aui-faux-avatar {
  width: 22px;
  height: 22px;
  flex-shrink: 0;
  border-radius: 9999px;
  background: var(--aui-accent-tint);
}

.aui-faux-lines {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  gap: 5px;
}

.aui-faux-line-strong {
  height: 6px;
  border-radius: 9999px;
  background: var(--aui-line-strong);
}

.aui-faux-line-soft {
  height: 6px;
  width: 60%;
  border-radius: 9999px;
  background: var(--aui-line);
}

.aui-drift-cursor {
  position: absolute;
  left: 42%;
  top: 53%;
  pointer-events: none;
  filter: drop-shadow(0 1px 1.5px rgba(0, 0, 0, 0.35));
}

.aui-screen-scrim {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(17, 19, 24, 0);
  transition: background-color 150ms ease;
}

.aui-screen-card:hover .aui-screen-scrim {
  background: rgba(17, 19, 24, 0.18);
}

.aui-screen-open-wrap {
  opacity: 0;
  transform: translateY(4px);
  transition: opacity 150ms ease, transform 150ms ease;
}

.aui-screen-card:hover .aui-screen-open-wrap {
  opacity: 1;
  transform: translateY(0);
}

.aui-agent-caption {
  margin-top: 10px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  padding: 0 2px;
  font-size: 13px;
  font-weight: 500;
  color: var(--aui-ink);
}

/* Fullscreen modal viewer */
.aui-viewer-overlay {
  position: fixed;
  inset: 0;
  z-index: 100;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 24px;
}

.aui-viewer-backdrop {
  position: absolute;
  inset: 0;
  background: var(--aui-scrim);
  animation: aui-fade-in 180ms ease-out both;
}

.aui-viewer-shell {
  position: relative;
  display: flex;
  max-height: 100%;
  flex-direction: column;
  overflow: hidden;
  border-radius: var(--aui-radius-modal);
  background: var(--aui-surface);
  padding: 0 8px 8px;
  box-shadow: var(--aui-shadow-overlay);
  animation: aui-pop-in 240ms var(--aui-ease-out-strong) both;
}

.aui-viewer-bar {
  display: flex;
  height: 44px;
  flex-shrink: 0;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 0 6px;
}

.aui-viewer-title-group {
  display: flex;
  min-width: 0;
  align-items: center;
  gap: 8px;
}

.aui-viewer-name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 13px;
  font-weight: 600;
  color: var(--aui-ink);
}

.aui-rec-badge {
  display: inline-flex;
  flex-shrink: 0;
  align-items: center;
  gap: 6px;
  border-radius: var(--aui-radius-pill);
  background: var(--aui-danger-tint);
  padding: 2px 8px 2px 6px;
  font-size: 11.5px;
  font-weight: 500;
  color: var(--aui-danger);
}

.aui-rec-badge.is-floating {
  position: absolute;
  top: 8px;
  right: 8px;
  z-index: 4;
  box-shadow: var(--aui-shadow-hairline);
}

.aui-rec-dot {
  width: 8px;
  height: 8px;
  border-radius: 9999px;
  background: var(--aui-danger);
  animation: aui-records-pulse 1.1s ease-in-out infinite;
}

.aui-viewer-controls {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  gap: 6px;
}

.aui-end-rec-btn {
  display: inline-flex;
  height: 27px;
  align-items: center;
  gap: 6px;
  border-radius: var(--aui-radius-pill);
  background: var(--aui-danger);
  padding: 0 12px 0 10px;
  font-size: 13px;
  font-weight: 500;
  line-height: 1;
  color: #ffffff;
  box-shadow: var(--aui-shadow-filled-highlight);
  transition: transform 150ms ease, filter 150ms ease;
}

.aui-end-rec-btn:hover {
  filter: brightness(0.95);
}

.aui-end-rec-btn:active {
  transform: scale(0.96);
}

.aui-end-square {
  width: 10px;
  height: 10px;
  border-radius: 2px;
  background: #ffffff;
}

.aui-viewer-stage {
  position: relative;
  min-height: 0;
  overflow: hidden;
  border-radius: var(--aui-radius-control);
  background: var(--aui-inset);
  cursor: none;
}

.aui-viewer-canvas {
  position: relative;
  aspect-ratio: 2964 / 1856;
  width: min(880px, 88vw);
  max-height: calc(100vh - 140px);
}

.aui-live-cursor {
  position: absolute;
  z-index: 10;
  pointer-events: none;
  filter: drop-shadow(0 1px 1.5px rgba(0, 0, 0, 0.35));
}

/* Large FauxWindow portal details */
.aui-faux-portal-head {
  display: flex;
  align-items: center;
  gap: 12px;
}

.aui-portal-h1 {
  font-size: 16px;
  font-weight: 600;
  color: var(--aui-ink);
}

.aui-portal-sub {
  font-size: 12.5px;
  color: var(--aui-ink-2);
}

.aui-portal-badge {
  margin-left: auto;
  border-radius: var(--aui-radius-pill);
  background: var(--aui-success-tint);
  padding: 4px 10px;
  font-size: 12px;
  font-weight: 500;
  color: var(--aui-success);
}

.aui-portal-card {
  display: flex;
  flex-direction: column;
  gap: 14px;
  border-radius: var(--aui-radius-card);
  background: var(--aui-inset);
  padding: 18px;
  box-shadow: var(--aui-shadow-hairline);
}

.aui-portal-field {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.aui-portal-label {
  font-size: 11.5px;
  font-weight: 500;
  color: var(--aui-ink-3);
}

.aui-portal-val {
  font-size: 13.5px;
  color: var(--aui-ink);
}

.aui-portal-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.aui-portal-chip {
  border-radius: var(--aui-radius-chip);
  background: var(--aui-surface);
  padding: 3px 8px;
  font-size: 11.5px;
  color: var(--aui-ink-2);
  box-shadow: var(--aui-shadow-hairline);
}

.aui-portal-status {
  font-size: 13px;
  font-weight: 500;
  color: var(--aui-accent-ink);
}
</style>
