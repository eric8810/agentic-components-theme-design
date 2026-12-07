<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import type { ApprovalQuestion } from "../../protocol/types";
import AuiButton from "../atoms/AuiButton.vue";
import AuiGlideMenu from "../atoms/AuiGlideMenu.vue";

const props = defineProps<{
  questions: ApprovalQuestion[];
}>();

const emit = defineEmits<{
  submitted: [answers: Record<string, string[]>];
}>();

const ROLL_MS = 400;
const AUTO_ADVANCE_MS = 480;

const stepIndex = ref(0);
const answers = ref<Record<string, string[]>>({});
const customText = ref<Record<string, string>>({});
const submitted = ref(false);
const dismissed = ref(false);

// Vertical slide viewport measurement (mirrors beautiful-ui ApprovalCard)
const questionEls = ref<(HTMLElement | null)[]>([]);
const viewportH = ref<number | undefined>(undefined);
const trackY = ref(0);
const animateSlide = ref(false);
const ready = ref(false);
let hasMeasured = false;
let advanceTimer: ReturnType<typeof setTimeout> | null = null;

// Odometer rolling counter state
const prevStepStr = ref("1");
const rollOld = ref("1");
const rollNew = ref("1");
const rolling = ref(false);
const rollShifted = ref(false);
const rollDir = ref<"up" | "down">("up");
let rollRaf1 = 0;
let rollRaf2 = 0;
let rollTimer: ReturnType<typeof setTimeout> | null = null;

const current = computed(() => props.questions[stepIndex.value]);
const isLast = computed(() => stepIndex.value === props.questions.length - 1);
const picked = computed(() => answers.value[current.value.id] ?? []);
const hasAnswer = computed(
  () => picked.value.length > 0 || Boolean(customText.value[current.value.id]?.trim()),
);

function clearAdvance() {
  if (advanceTimer) {
    clearTimeout(advanceTimer);
    advanceTimer = null;
  }
}

function setQuestionEl(el: unknown, idx: number) {
  questionEls.value[idx] = el instanceof HTMLElement ? el : null;
}

function syncViewport(withAnim: boolean) {
  const item = questionEls.value[stepIndex.value];
  if (!item) return;
  const reduce =
    typeof window !== "undefined" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  viewportH.value = item.offsetHeight;
  trackY.value = item.offsetTop;
  animateSlide.value = withAnim && !reduce;
}

watch(
  () => stepIndex.value,
  (nextIdx) => {
    const nextVal = String(nextIdx + 1);
    const fromVal = prevStepStr.value;
    if (fromVal !== nextVal) {
      prevStepStr.value = nextVal;
      const fromN = parseInt(fromVal, 10);
      const toN = parseInt(nextVal, 10);
      rollDir.value = Number.isFinite(fromN) && Number.isFinite(toN) && toN < fromN ? "down" : "up";
      rollOld.value = fromVal;
      rollNew.value = nextVal;
      rolling.value = true;
      rollShifted.value = false;
      cancelAnimationFrame(rollRaf1);
      cancelAnimationFrame(rollRaf2);
      if (rollTimer) clearTimeout(rollTimer);
      rollRaf1 = requestAnimationFrame(() => {
        rollRaf2 = requestAnimationFrame(() => {
          rollShifted.value = true;
        });
      });
      rollTimer = setTimeout(() => {
        rolling.value = false;
        rollOld.value = nextVal;
        rollShifted.value = false;
      }, ROLL_MS);
    }
  },
);

watch(
  [stepIndex, answers, customText, dismissed, submitted],
  async () => {
    await nextTick();
    if (dismissed.value || submitted.value) return;
    const withAnim = hasMeasured;
    hasMeasured = true;
    syncViewport(withAnim);
    ready.value = true;
  },
  { deep: true },
);

onMounted(async () => {
  await nextTick();
  syncViewport(false);
  hasMeasured = true;
  ready.value = true;
  requestAnimationFrame(() => syncViewport(false));
});

onUnmounted(() => {
  clearAdvance();
  cancelAnimationFrame(rollRaf1);
  cancelAnimationFrame(rollRaf2);
  if (rollTimer) clearTimeout(rollTimer);
});

function goTo(next: number) {
  clearAdvance();
  stepIndex.value = Math.min(Math.max(next, 0), props.questions.length - 1);
}

function send() {
  clearAdvance();
  submitted.value = true;
  emit("submitted", answers.value);
}

function advance() {
  if (isLast.value) send();
  else goTo(stepIndex.value + 1);
}

function toggleOption(q: ApprovalQuestion, opt: string) {
  const existing = answers.value[q.id] ?? [];
  if (q.mode === "single") {
    answers.value = { ...answers.value, [q.id]: [opt] };
    customText.value = { ...customText.value, [q.id]: "" };
    clearAdvance();
    advanceTimer = setTimeout(() => {
      if (!submitted.value && !dismissed.value) advance();
    }, AUTO_ADVANCE_MS);
  } else {
    const next = existing.includes(opt)
      ? existing.filter((x) => x !== opt)
      : [...existing, opt];
    answers.value = { ...answers.value, [q.id]: next };
  }
}

function reset() {
  clearAdvance();
  stepIndex.value = 0;
  prevStepStr.value = "1";
  rollOld.value = "1";
  rollNew.value = "1";
  rolling.value = false;
  answers.value = {};
  customText.value = {};
  submitted.value = false;
  dismissed.value = false;
  hasMeasured = false;
}

const digitSlots = computed(() => {
  const chars = rolling.value ? rollNew.value : rollOld.value;
  return Array.from({ length: chars.length }, (_, i) => {
    const o = rollOld.value[i] ?? "";
    const n = chars[i] ?? "";
    const changed = rolling.value && o !== n;
    const top = rollDir.value === "down" ? n : o;
    const bottom = rollDir.value === "down" ? o : n;
    const restY = rollDir.value === "down" ? "0" : "-1em";
    const startY = rollDir.value === "down" ? "-1em" : "0";
    return { key: `${i}-${o}-${n}-${rollDir.value}`, changed, n, top, bottom, y: rollShifted.value ? restY : startY };
  });
});
</script>

<template>
  <div class="aui-approval-wrap">
    <AuiButton v-if="dismissed" variant="secondary" size="sm" @click="dismissed = false">
      Open approval
    </AuiButton>

    <div v-else-if="submitted" class="aui-approval-done">
      <span class="aui-sent-pill">
        <span class="aui-sent-check">✓</span>
        Answers sent
      </span>
      <button type="button" class="aui-reset-link" @click="reset">Start over</button>
    </div>

    <div v-else class="aui-card aui-approval-card">
      <button
        type="button"
        aria-label="Dismiss approval"
        class="aui-icon-btn aui-dismiss"
        @click="clearAdvance(); dismissed = true"
      >
        <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round">
          <path d="M18 6L6 18M6 6l12 12" />
        </svg>
      </button>

      <div class="aui-card-pad" aria-live="polite">
        <div
          class="aui-q-viewport"
          :style="{
            height: viewportH !== undefined ? `${viewportH}px` : undefined,
            transition: animateSlide ? 'height 360ms cubic-bezier(0.22, 1, 0.36, 1)' : undefined,
          }"
        >
          <div
            class="aui-q-track"
            :style="{
              transform: `translate3d(0, ${-trackY}px, 0)`,
              transition: animateSlide ? 'transform 360ms cubic-bezier(0.22, 1, 0.36, 1)' : undefined,
            }"
          >
            <div
              v-for="(q, qIdx) in questions"
              v-show="ready || qIdx === stepIndex"
              :key="q.id"
              :ref="(el) => setQuestionEl(el, qIdx)"
              class="aui-q-slide"
              :aria-hidden="qIdx !== stepIndex"
              :style="{
                opacity: qIdx === stepIndex ? 1 : 0.25,
                pointerEvents: qIdx === stepIndex ? 'auto' : 'none',
                transition: animateSlide ? 'opacity 260ms ease' : undefined,
              }"
            >
              <div class="aui-q-title">{{ q.prompt }}</div>

              <AuiGlideMenu class="aui-options" radius="control">
                <button
                  v-for="opt in q.options"
                  :key="opt"
                  type="button"
                  data-menu-row
                  :tabindex="qIdx === stepIndex ? 0 : -1"
                  :aria-pressed="(answers[q.id] ?? []).includes(opt)"
                  class="aui-opt-row"
                  @click="toggleOption(q, opt)"
                >
                  <span
                    class="aui-indicator"
                    :class="[q.mode === 'single' ? 'is-radio' : 'is-check', { on: (answers[q.id] ?? []).includes(opt) }]"
                  >
                    <span v-if="q.mode === 'single'" class="aui-radio-dot" />
                    <svg v-else width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
                      <path d="M20 6L9 17l-5-5" />
                    </svg>
                  </span>
                  <span class="aui-opt-label" :class="{ on: (answers[q.id] ?? []).includes(opt) }">{{ opt }}</span>
                </button>

                <label data-menu-row class="aui-opt-row">
                  <input
                    v-model="customText[q.id]"
                    type="text"
                    :tabindex="qIdx === stepIndex ? 0 : -1"
                    placeholder="Something else…"
                    aria-label="Custom answer"
                    class="aui-custom-input"
                    @keydown.enter.prevent="hasAnswer && advance()"
                  />
                </label>
              </AuiGlideMenu>
            </div>
          </div>
        </div>
      </div>

      <div class="aui-card-footer aui-approval-footer">
        <div class="aui-stepper tabular-nums">
          <button
            type="button"
            aria-label="Previous question"
            :disabled="stepIndex <= 0"
            class="aui-step-btn"
            @click="goTo(stepIndex - 1)"
          >
            ‹
          </button>
          <span class="aui-step-counter">
            <template v-for="slot in digitSlots" :key="slot.key">
              <span v-if="!slot.changed">{{ slot.n }}</span>
              <span v-else class="aui-roll-window">
                <span class="aui-roll-track" :style="{ transform: `translateY(${slot.y})` }">
                  <span class="aui-roll-digit">{{ slot.top }}</span>
                  <span class="aui-roll-digit">{{ slot.bottom }}</span>
                </span>
              </span>
            </template>
            <span> / {{ questions.length }}</span>
          </span>
          <button
            type="button"
            aria-label="Next question"
            :disabled="isLast"
            class="aui-step-btn"
            @click="goTo(stepIndex + 1)"
          >
            ›
          </button>
        </div>

        <div class="aui-footer-btns">
          <AuiButton
            variant="ghost"
            size="sm"
            @click="isLast ? (clearAdvance(), (dismissed = true)) : goTo(stepIndex + 1)"
          >
            Skip
          </AuiButton>
          <AuiButton variant="accent" size="sm" :disabled="!hasAnswer" @click="advance">
            {{ isLast ? "Send" : "Continue" }}
          </AuiButton>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.aui-approval-wrap {
  width: 100%;
  max-width: 320px;
}
.aui-approval-card {
  position: relative;
  animation: aui-fade-up 380ms var(--aui-ease-out-strong) both;
}
.aui-dismiss {
  position: absolute;
  top: 10px;
  right: 10px;
  z-index: 10;
}
.aui-q-viewport {
  overflow: hidden;
}
.aui-q-track {
  display: flex;
  flex-direction: column;
  gap: 26px;
  will-change: transform;
}
.aui-q-title {
  padding-right: 28px;
  font-size: 14px;
  font-weight: 500;
  color: var(--aui-ink);
}
.aui-options {
  margin-top: 10px;
}
.aui-opt-row {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 5px 8px 5px 5px;
  border-radius: var(--aui-radius-control);
  text-align: left;
}
.aui-indicator {
  display: inline-flex;
  width: 16px;
  height: 16px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  box-shadow: inset 0 0 0 1.5px var(--aui-line-strong);
  color: transparent;
  transition: background-color 180ms ease, color 180ms ease, box-shadow 180ms ease;
}
.aui-indicator.is-radio { border-radius: var(--aui-radius-pill); }
.aui-indicator.is-check { border-radius: 5px; }
.aui-indicator.on {
  background: var(--aui-ink);
  color: var(--aui-on-primary);
  box-shadow: none;
}
.aui-radio-dot {
  width: 6px;
  height: 6px;
  border-radius: var(--aui-radius-pill);
  background: var(--aui-on-primary);
  transform: scale(0);
  transition: transform 180ms var(--aui-ease-out-strong);
}
.aui-indicator.on .aui-radio-dot {
  transform: scale(1);
}
.aui-opt-label {
  font-size: 13px;
  color: var(--aui-ink-2);
}
.aui-opt-label.on {
  color: var(--aui-ink);
}
.aui-custom-input {
  width: 100%;
  border: 0;
  background: transparent;
  padding-left: 4px;
  font-size: 13px;
  color: var(--aui-ink);
}
.aui-custom-input::placeholder {
  color: var(--aui-ink-3);
}
.aui-approval-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}
.aui-stepper {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: 12px;
  font-weight: 500;
  color: var(--aui-ink-3);
}
.aui-step-counter {
  display: inline-flex;
  align-items: center;
}
.aui-roll-window {
  display: inline-block;
  position: relative;
  overflow: hidden;
  height: 1em;
  line-height: 1em;
  vertical-align: -0.05em;
}
.aui-roll-track {
  display: flex;
  flex-direction: column;
  transition: transform 350ms cubic-bezier(0.4, 0, 0.2, 1);
}
.aui-roll-digit {
  height: 1em;
  line-height: 1em;
}
.aui-step-btn {
  display: inline-flex;
  width: 18px;
  height: 18px;
  align-items: center;
  justify-content: center;
  border-radius: 5px;
  color: var(--aui-ink-3);
}
.aui-step-btn:hover:not(:disabled) { color: var(--aui-ink); }
.aui-step-btn:disabled { opacity: 0.3; pointer-events: none; }
.aui-footer-btns {
  display: flex;
  align-items: center;
  gap: 6px;
}
.aui-approval-done {
  display: inline-flex;
  align-items: center;
  gap: 12px;
  animation: aui-pop-in 260ms var(--aui-ease-out-strong) both;
}
.aui-sent-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  border-radius: var(--aui-radius-pill);
  background: var(--aui-success-tint);
  padding: 4px 10px 4px 4px;
  font-size: 12.5px;
  font-weight: 500;
  color: var(--aui-success);
}
.aui-sent-check {
  display: inline-flex;
  width: 18px;
  height: 18px;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-pill);
  background: var(--aui-success);
  color: #fff;
  font-size: 11px;
}
.aui-reset-link {
  font-size: 12px;
  font-weight: 500;
  color: var(--aui-ink-3);
}
.aui-reset-link:hover { color: var(--aui-ink); }
</style>
