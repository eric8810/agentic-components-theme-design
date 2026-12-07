<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import AuiGlideMenu from "../atoms/AuiGlideMenu.vue";

const props = withDefaults(
  defineProps<{
    placeholder?: string;
  }>(),
  { placeholder: "Ask the agent, type @source or /command…" },
);

const emit = defineEmits<{
  send: [payload: { text: string; model: string }];
}>();

const MODELS = [
  { id: "aui-pro", name: "AUI Pro", tag: "Flagship" },
  { id: "aui-fast", name: "AUI Fast", tag: "Balanced" },
  { id: "aui-mini", name: "AUI Mini", tag: "Edge" },
];
const COMMANDS = [
  { key: "approve", name: "/approve", desc: "Trigger HITL approval flow" },
  { key: "diff", name: "/diff", desc: "Inspect staged tool calls & diffs" },
  { key: "audit", name: "/audit", desc: "Run token compliance summary" },
];
const SOURCES = [
  { key: "tokens", name: "tokens.json", desc: "W3C DTCG single source" },
  { key: "protocol", name: "agent-protocol", desc: "StreamEvent & ContentBlock" },
];

const anchorRef = ref<HTMLElement | null>(null);
const textareaRef = ref<HTMLTextAreaElement | null>(null);
const draft = ref("");
const model = ref(MODELS[0]);
const modelOpen = ref(false);
const menuDismissed = ref(false);
const activeMenuIdx = ref(0);
const isMultiline = ref(false);
let suppressLineBreakUntil = 0;

const triggerMatch = computed(() => /(^|\s)([@/])([\w-]*)$/.exec(draft.value));
const triggerMenu = computed<"at" | "slash" | null>(() => {
  if (menuDismissed.value || !triggerMatch.value) return null;
  return triggerMatch.value[2] === "@" ? "at" : "slash";
});
const queryStr = computed(() => (triggerMatch.value?.[3] ?? "").toLowerCase());

const menuRows = computed(() => {
  const pool =
    triggerMenu.value === "at"
      ? SOURCES
      : triggerMenu.value === "slash"
        ? COMMANDS
        : [];
  if (!queryStr.value) return pool;
  return pool.filter(
    (r) =>
      r.name.toLowerCase().includes(queryStr.value) ||
      r.desc.toLowerCase().includes(queryStr.value),
  );
});

const canSend = computed(() => draft.value.trim().length > 0);

watch(
  () => [triggerMenu.value, queryStr.value],
  () => {
    activeMenuIdx.value = 0;
  },
);

watch(
  () => draft.value,
  async () => {
    menuDismissed.value = false;
    await nextTick();
    autoResize();
  },
);

function autoResize() {
  const ta = textareaRef.value;
  if (!ta) return;
  ta.style.height = "auto";
  const nextH = Math.min(ta.scrollHeight, 140);
  ta.style.height = `${nextH}px`;
  isMultiline.value = draft.value.includes("\n") || nextH > 34;
}

function pickToken(name: string) {
  suppressLineBreakUntil = Date.now() + 120;
  const cleaned = draft.value.replace(/\n+$/, "");
  draft.value = cleaned.replace(
    /([@/])[\w-]*$/,
    triggerMenu.value === "at" ? `@${name} ` : `${name} `,
  );
  menuDismissed.value = true;
  nextTick(() => {
    draft.value = draft.value.replace(/\n+$/, "");
    menuDismissed.value = true;
    autoResize();
    textareaRef.value?.focus();
  });
}

function onBeforeInput(event: InputEvent) {
  if (Date.now() < suppressLineBreakUntil && event.inputType === "insertLineBreak") {
    event.preventDefault();
  }
}

function onInput(event: Event) {
  const ta = event.target as HTMLTextAreaElement;
  if (Date.now() < suppressLineBreakUntil && ta.value.endsWith("\n")) {
    ta.value = ta.value.replace(/\n+$/, "");
  }
  draft.value = ta.value;
}

function submit() {
  if (!canSend.value) return;
  emit("send", { text: draft.value.trim(), model: model.value.name });
  draft.value = "";
  modelOpen.value = false;
  menuDismissed.value = false;
  isMultiline.value = false;
  nextTick(autoResize);
}

function onKeydown(event: KeyboardEvent) {
  if (triggerMenu.value && menuRows.value.length > 0) {
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      const len = menuRows.value.length;
      activeMenuIdx.value =
        (activeMenuIdx.value + (event.key === "ArrowDown" ? 1 : len - 1)) % len;
      return;
    }
    if ((event.key === "Enter" && !event.shiftKey && !event.isComposing) || event.key === "Tab") {
      event.preventDefault();
      const row = menuRows.value[activeMenuIdx.value];
      if (row) pickToken(row.name);
      return;
    }
  }
  if (event.key === "Escape") {
    modelOpen.value = false;
    menuDismissed.value = true;
    return;
  }
  if (event.key === "Enter" && !event.shiftKey && !event.isComposing) {
    event.preventDefault();
    submit();
  }
}

function onDocPointerDown(event: PointerEvent) {
  if (!anchorRef.value) return;
  if (!anchorRef.value.contains(event.target as Node | null)) {
    modelOpen.value = false;
    menuDismissed.value = true;
  }
}

onMounted(() => {
  autoResize();
  document.addEventListener("pointerdown", onDocPointerDown);
});
onUnmounted(() => {
  document.removeEventListener("pointerdown", onDocPointerDown);
});
</script>

<template>
  <div ref="anchorRef" class="aui-prompt-anchor">
    <div v-if="triggerMenu" class="aui-popover-menu" role="listbox">
      <AuiGlideMenu
        v-if="menuRows.length > 0"
        radius="chip"
        :active-index="activeMenuIdx"
      >
        <button
          v-for="(row, idx) in menuRows"
          :key="row.key"
          type="button"
          role="option"
          :aria-selected="idx === activeMenuIdx"
          data-menu-row
          class="aui-menu-row"
          @mouseenter="activeMenuIdx = idx"
          @mousedown.prevent
          @click="pickToken(row.name)"
        >
          <span class="aui-menu-name">{{ row.name }}</span>
          <span class="aui-menu-desc">{{ row.desc }}</span>
        </button>
      </AuiGlideMenu>
      <div v-else class="aui-menu-empty">No matches for “{{ queryStr }}”</div>
      <div class="aui-menu-foot">
        {{ triggerMenu === "at" ? "↑↓ navigate · Enter to cite source" : "↑↓ navigate · Enter to insert command" }}
      </div>
    </div>

    <div v-if="modelOpen" class="aui-model-menu">
      <AuiGlideMenu radius="chip">
        <button
          v-for="m in MODELS"
          :key="m.id"
          type="button"
          data-menu-row
          class="aui-menu-row"
          @mousedown.prevent
          @click="model = m; modelOpen = false; textareaRef?.focus()"
        >
          <span class="aui-menu-name">{{ m.name }}</span>
          <span class="aui-menu-tag">{{ m.tag }}</span>
          <span class="aui-menu-check">{{ m.id === model.id ? "✓" : "" }}</span>
        </button>
      </AuiGlideMenu>
    </div>

    <div class="aui-composer" :class="{ multiline: isMultiline }">
      <textarea
        ref="textareaRef"
        :value="draft"
        rows="1"
        :placeholder="props.placeholder"
        aria-label="Prompt"
        class="aui-textarea"
        @beforeinput="onBeforeInput"
        @input="onInput"
        @keydown="onKeydown"
      />
      <div class="aui-composer-bar">
        <button
          type="button"
          class="aui-model-trigger"
          :aria-expanded="modelOpen"
          @click="modelOpen = !modelOpen"
        >
          <span>{{ model.name }}</span>
          <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" class="aui-caret">
            <path d="M6 9l6 6 6-6" />
          </svg>
        </button>

        <button
          type="button"
          aria-label="Send message"
          :disabled="!canSend"
          class="aui-send-btn"
          :class="{ ready: canSend }"
          @click="submit"
        >
          <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round">
            <path d="M12 19V5M5 12l7-7 7 7" />
          </svg>
        </button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.aui-prompt-anchor {
  position: relative;
  width: 100%;
}
.aui-popover-menu,
.aui-model-menu {
  position: absolute;
  bottom: calc(100% + 8px);
  z-index: 20;
  border-radius: var(--aui-radius-card);
  background: var(--aui-surface);
  padding: 4px;
  box-shadow: var(--aui-shadow-raised);
  animation: aui-pop-in 180ms var(--aui-ease-out-strong) both;
  transform-origin: bottom left;
}
.aui-popover-menu {
  left: 0;
  right: 0;
}
.aui-model-menu {
  left: 12px;
  width: 184px;
}
.aui-menu-row {
  position: relative;
  z-index: 1;
  display: flex;
  height: 32px;
  width: 100%;
  align-items: center;
  gap: 8px;
  border-radius: var(--aui-radius-chip);
  padding: 0 8px;
  text-align: left;
}
.aui-menu-name {
  font-size: 12.5px;
  font-weight: 500;
  color: var(--aui-ink);
}
.aui-menu-desc {
  font-size: 12px;
  color: var(--aui-ink-3);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.aui-menu-tag {
  margin-left: auto;
  font-size: 11px;
  color: var(--aui-ink-3);
}
.aui-menu-check {
  width: 12px;
  font-size: 12px;
  color: var(--aui-ink);
}
.aui-menu-empty {
  display: flex;
  height: 34px;
  align-items: center;
  padding: 0 8px;
  font-size: 12px;
  color: var(--aui-ink-3);
}
.aui-menu-foot {
  margin-top: 4px;
  border-top: 1px solid var(--aui-line);
  padding: 6px 8px 4px;
  font-size: 11px;
  color: var(--aui-ink-3);
}
/* Single crisp hairline ring via shadow-card only (no double 2px border-on-shadow ring) */
.aui-composer {
  display: flex;
  flex-direction: column;
  gap: 8px;
  border-radius: 18px;
  background: var(--aui-surface);
  padding: 10px 12px 9px;
  box-shadow: var(--aui-shadow-card);
  transition: box-shadow 150ms ease, border-radius 150ms ease;
}
.aui-composer.multiline {
  border-radius: var(--aui-radius-composer-tall);
}
.aui-composer:focus-within {
  box-shadow: 0 0 0 1px var(--aui-line-strong), 0 1px 2px rgba(0, 0, 0, 0.06), 0 3px 10px rgba(0, 0, 0, 0.06);
}
:global(.dark) .aui-composer:focus-within {
  box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.2), 0 2px 6px rgba(0, 0, 0, 0.28);
}
.aui-textarea {
  width: 100%;
  min-height: 22px;
  max-height: 140px;
  resize: none;
  border: 0;
  background: transparent;
  padding: 0 2px;
  font-size: 13.5px;
  line-height: 1.5;
  color: var(--aui-ink);
}
.aui-textarea::placeholder {
  color: var(--aui-ink-3);
}
.aui-composer-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
}
.aui-model-trigger {
  display: inline-flex;
  height: 28px;
  align-items: center;
  gap: 5px;
  border-radius: var(--aui-radius-control);
  padding: 0 8px;
  font-size: 12px;
  font-weight: 500;
  color: var(--aui-ink-2);
  transition: background-color 120ms ease, color 120ms ease;
}
.aui-model-trigger:hover {
  background: var(--aui-hover);
  color: var(--aui-ink);
}
.aui-caret { color: var(--aui-ink-3); }
.aui-send-btn {
  display: inline-flex;
  width: 28px;
  height: 28px;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-control);
  background: var(--aui-line-strong);
  color: var(--aui-ink-2);
  transition: background-color 180ms ease, color 180ms ease, transform 150ms ease;
}
.aui-send-btn.ready {
  background: var(--aui-ink);
  color: var(--aui-surface);
}
.aui-send-btn.ready:active {
  transform: scale(0.94);
}
</style>
