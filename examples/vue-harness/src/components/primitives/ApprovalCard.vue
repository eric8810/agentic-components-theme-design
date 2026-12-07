<script lang="ts">
export type ApprovalQuestion = {
  q: string;
  type: "radio" | "check";
  options: string[];
};

const DEFAULT_QUESTIONS: ApprovalQuestion[] = [
  {
    q: "How many flavors should we launch?",
    type: "radio",
    options: ["Three (core line)", "Five (full case)", "Just one hero"],
  },
  {
    q: "Which mix-ins should we stock?",
    type: "check",
    options: ["Chocolate chips", "Waffle bits", "Sprinkles"],
  },
  {
    q: "Which market do we enter first?",
    type: "radio",
    options: ["Food trucks", "Grocery freezers", "Scoop shops"],
  },
];
</script>

<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import AuiButton from "../atoms/AuiButton.vue";
import AuiGlideMenu from "../atoms/AuiGlideMenu.vue";

const props = withDefaults(
  defineProps<{
    questions?: ApprovalQuestion[];
    resettable?: boolean;
  }>(),
  {
    questions: () => DEFAULT_QUESTIONS,
    resettable: true,
  },
);

const emit = defineEmits<{
  submitted: [answers: Record<number, number[]>];
}>();

const ROLL_MS = 400;
const AUTO_ADVANCE_MS = 480;

const qi = ref(0);
const answers = ref<Record<number, number[]>>({});
const custom = ref<Record<number, string>>({});
const sent = ref(false);
const open = ref(true);

const questionEls = ref<(HTMLElement | null)[]>([]);
const viewportH = ref<number | undefined>(undefined);
const trackY = ref(0);
const animateSlide = ref(false);
const ready = ref(false);
let measured = false;
let advanceTimer: ReturnType<typeof setTimeout> | null = null;

// RollingDigits odometer state
const prevCounter = ref(`1 / ${props.questions.length}`);
const rollOld = ref(`1 / ${props.questions.length}`);
const rollNew = ref(`1 / ${props.questions.length}`);
const rolling = ref(false);
const rollShifted = ref(false);
const rollDir = ref<"up" | "down">("up");
let rollRaf1 = 0;
let rollRaf2 = 0;
let rollTimer: ReturnType<typeof setTimeout> | null = null;

const last = computed(() => qi.value === props.questions.length - 1);
const selected = computed(() => answers.value[qi.value] ?? []);
const hasAnswer = computed(
  () => selected.value.length > 0 || Boolean(custom.value[qi.value]?.trim()),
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
  const item = questionEls.value[qi.value];
  if (!item) return;
  const reduce =
    typeof window !== "undefined" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  viewportH.value = item.offsetHeight;
  trackY.value = item.offsetTop;
  animateSlide.value = withAnim && !reduce;
}

watch(
  () => qi.value,
  (nextIdx) => {
    const value = `${nextIdx + 1} / ${props.questions.length}`;
    if (prevCounter.value !== value) {
      const from = prevCounter.value;
      prevCounter.value = value;
      const fromN = parseInt(from, 10);
      const toN = parseInt(value, 10);
      rollDir.value = Number.isFinite(fromN) && Number.isFinite(toN) && toN < fromN ? "down" : "up";
      rollOld.value = from;
      rollNew.value = value;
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
        rollOld.value = value;
        rollShifted.value = false;
      }, ROLL_MS);
    }
  },
);

watch(
  [qi, answers, custom, open, sent],
  async () => {
    await nextTick();
    if (!open.value || sent.value) return;
    const withAnim = measured;
    measured = true;
    syncViewport(withAnim);
    ready.value = true;
  },
  { deep: true },
);

onMounted(async () => {
  await nextTick();
  syncViewport(false);
  measured = true;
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
  qi.value = Math.min(Math.max(next, 0), props.questions.length - 1);
}

function send() {
  clearAdvance();
  sent.value = true;
  emit("submitted", answers.value);
}

function advance() {
  if (last.value) send();
  else goTo(qi.value + 1);
}

function toggleOption(qIdx: number, optIndex: number) {
  if (qIdx !== qi.value) return;
  const type = props.questions[qIdx].type;
  const picked = answers.value[qIdx] ?? [];
  const next =
    type === "radio"
      ? [optIndex]
      : picked.includes(optIndex)
        ? picked.filter((item) => item !== optIndex)
        : [...picked, optIndex];
  answers.value = { ...answers.value, [qIdx]: next };

  if (type === "radio") {
    custom.value = { ...custom.value, [qIdx]: "" };
    clearAdvance();
    advanceTimer = setTimeout(() => {
      if (last.value) send();
      else qi.value = Math.min(props.questions.length - 1, qi.value + 1);
    }, AUTO_ADVANCE_MS);
  }
}

function onCustomInput(qIdx: number, val: string) {
  if (qIdx !== qi.value) return;
  custom.value = { ...custom.value, [qIdx]: val };
  if (props.questions[qIdx].type === "radio") {
    answers.value = { ...answers.value, [qIdx]: [] };
  }
}

function reset() {
  clearAdvance();
  qi.value = 0;
  const initial = `1 / ${props.questions.length}`;
  prevCounter.value = initial;
  rollOld.value = initial;
  rollNew.value = initial;
  rolling.value = false;
  answers.value = {};
  custom.value = {};
  sent.value = false;
  open.value = true;
  measured = false;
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
    return {
      key: `${i}-${o}-${n}-${rollDir.value}`,
      changed,
      n,
      top,
      bottom,
      y: rollShifted.value ? restY : startY,
    };
  });
});
</script>

<template>
  <div class="aui-approval-wrap">
    <button v-if="!open" type="button" class="aui-reopen-btn" @click="open = true">
      Open approval
    </button>

    <div v-else-if="sent" class="aui-approval-done">
      <span class="aui-sent-pill">
        <span class="aui-sent-check">
          <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
            <path d="M20 6L9 17l-5-5" />
          </svg>
        </span>
        Answers sent
      </span>
      <button v-if="resettable" type="button" class="aui-reset-link" @click="reset">
        Start over
      </button>
    </div>

    <div v-else class="aui-card aui-approval-card">
      <button
        type="button"
        aria-label="Dismiss"
        class="aui-icon-btn aui-dismiss"
        @click="clearAdvance(); open = false"
      >
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round">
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
              v-for="(question, qIdx) in questions"
              v-show="ready || qIdx === qi"
              :key="qIdx"
              :ref="(el) => setQuestionEl(el, qIdx)"
              :aria-hidden="qIdx !== qi ? 'true' : undefined"
              :style="{
                opacity: qIdx === qi ? 1 : 0,
                pointerEvents: qIdx === qi ? 'auto' : 'none',
                transition: animateSlide ? 'opacity 360ms cubic-bezier(0.22, 1, 0.36, 1)' : undefined,
              }"
            >
              <div class="aui-q-title">{{ question.q }}</div>

              <AuiGlideMenu class="aui-options" radius="control" gap="4px">
                <button
                  v-for="(option, optIdx) in question.options"
                  :key="option"
                  type="button"
                  data-menu-row
                  :aria-pressed="(answers[qIdx] ?? []).includes(optIdx)"
                  :tabindex="qIdx === qi ? 0 : -1"
                  class="aui-opt-row"
                  @click="toggleOption(qIdx, optIdx)"
                >
                  <span
                    class="aui-indicator"
                    :class="[
                      question.type === 'radio' ? 'is-radio' : 'is-check',
                      { on: (answers[qIdx] ?? []).includes(optIdx) },
                    ]"
                  >
                    <span v-if="question.type === 'radio'" class="aui-radio-dot" />
                    <svg v-else width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
                      <path d="M20 6L9 17l-5-5" />
                    </svg>
                  </span>
                  <span
                    class="aui-opt-label"
                    :class="{ on: (answers[qIdx] ?? []).includes(optIdx) }"
                  >
                    {{ option }}
                  </span>
                </button>

                <label data-menu-row class="aui-opt-row">
                  <input
                    :value="custom[qIdx] ?? ''"
                    type="text"
                    :tabindex="qIdx === qi ? 0 : -1"
                    placeholder="Something else…"
                    aria-label="Custom answer"
                    class="aui-custom-input"
                    @input="onCustomInput(qIdx, ($event.target as HTMLInputElement).value)"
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
            :disabled="qi <= 0"
            class="aui-step-btn"
            @click="goTo(qi - 1)"
          >
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
              <path d="M18 15l-6-6-6 6" />
            </svg>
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
          </span>
          <button
            type="button"
            aria-label="Next question"
            :disabled="last"
            class="aui-step-btn"
            @click="goTo(qi + 1)"
          >
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
              <path d="M6 9l6 6 6-6" />
            </svg>
          </button>
        </div>

        <div class="aui-footer-btns">
          <AuiButton
            variant="ghost"
            size="sm"
            @click="last ? (clearAdvance(), (open = false)) : goTo(qi + 1)"
          >
            Skip
          </AuiButton>
          <AuiButton variant="accent" size="sm" :disabled="!hasAnswer" @click="advance">
            {{ last ? "Send" : "Continue" }}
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

.aui-reopen-btn {
  border-radius: var(--aui-radius-control);
  background: var(--aui-surface);
  padding: 8px 12px;
  font-size: 12.5px;
  font-weight: 500;
  color: var(--aui-ink);
  box-shadow: var(--aui-shadow-btn);
  transition: background-color 150ms ease;
}

.aui-reopen-btn:hover {
  background: var(--aui-hover);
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
  z-index: 10;
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 4px 8px 4px 4px;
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
  transition: background-color 200ms ease, color 200ms ease, box-shadow 200ms ease;
}

.aui-indicator.is-radio {
  border-radius: 9999px;
}

.aui-indicator.is-check {
  border-radius: 5px;
}

.aui-indicator.on {
  background: var(--aui-ink);
  color: var(--aui-on-primary);
  box-shadow: none;
}

.aui-radio-dot {
  width: 6px;
  height: 6px;
  border-radius: 9999px;
  background: var(--aui-on-primary);
  transform: scale(0);
  transition: transform 200ms ease;
}

.aui-indicator.on .aui-radio-dot {
  transform: scale(1);
}

.aui-opt-label {
  font-size: 13px;
  line-height: 1.25;
  color: var(--aui-ink-2);
  transition: color 200ms ease;
}

.aui-opt-label.on {
  color: var(--aui-ink);
}

.aui-custom-input {
  min-width: 0;
  flex: 1;
  border: 0;
  background: transparent;
  padding-left: 6px;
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
  color: var(--aui-ink-3);
}

.aui-step-counter {
  display: inline-flex;
  align-items: center;
  font-size: 12px;
  font-weight: 500;
  letter-spacing: -0.1px;
  line-height: 1;
  color: var(--aui-ink-3);
  white-space: pre;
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
  transition: color 100ms ease;
}

.aui-step-btn:hover:not(:disabled) {
  color: var(--aui-ink);
}

.aui-step-btn:disabled {
  opacity: 0.3;
  pointer-events: none;
}

.aui-footer-btns {
  margin-right: -2px;
  display: flex;
  align-items: center;
  gap: 6px;
}

.aui-approval-done {
  display: flex;
  width: 100%;
  max-width: 320px;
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
  border-radius: 9999px;
  background: var(--aui-success);
  color: #ffffff;
}

.aui-reset-link {
  font-size: 12px;
  font-weight: 500;
  color: var(--aui-ink-3);
  transition: color 150ms ease;
}

.aui-reset-link:hover {
  color: var(--aui-ink);
}
</style>
