<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import AuiGlideMenu from "../atoms/AuiGlideMenu.vue";

type Source = {
  key: string;
  name: string;
  desc: string;
  glyph?: "clip" | "chart" | "layers" | "globe";
  brand?: "figma" | "slack" | "gmail";
  attach?: boolean;
  connect?: boolean;
};

const SOURCES: Source[] = [
  { key: "attach", name: "Add photos & files", desc: "Upload from your computer", glyph: "clip", attach: true },
  { key: "scoop", name: "Scoop Data", desc: "Sales & churn metrics", glyph: "chart" },
  { key: "flavors", name: "Flavor records", desc: "26 makers, tags, links", glyph: "layers" },
  { key: "web", name: "Web search", desc: "Real-time news and info", glyph: "globe" },
  { key: "figma", name: "Figma", desc: "Design-to-code workflows", brand: "figma" },
  { key: "slack", name: "Slack", desc: "Read and manage Slack", brand: "slack" },
  { key: "gmail", name: "Gmail", desc: "Read and manage Gmail", brand: "gmail", connect: true },
];

const COMMANDS = [
  { key: "compare", name: "/compare", desc: "Flavor vs. last summer" },
  { key: "churn-plan", name: "/churn-plan", desc: "Draft a churn schedule" },
  { key: "restock", name: "/restock", desc: "Build a reorder list" },
  { key: "draft-email", name: "/draft-email", desc: "Write a supplier email" },
  { key: "summarize", name: "/summarize", desc: "Digest the thread so far" },
];

const MODELS = [
  { key: "sprinkles-5", name: "Sprinkles 5", tag: "Flagship" },
  { key: "vanilla-1", name: "Vanilla 1", tag: "Basic" },
  { key: "freezer-burn", name: "Freezer Burn 0.4", tag: "Stale" },
];

const FILES = ["flavor-chart.png", "summer-menu.pdf", "pos-export.csv"];
const DICTATION = "Compare pistachio weekends to last summer";

function parseToken(draft: string): { kind: "at" | "slash"; query: string; start: number } | null {
  const match = /(^|\s)([@/])([\w-]*)$/.exec(draft);
  if (!match) return null;
  return {
    kind: match[2] === "@" ? "at" : "slash",
    query: match[3].toLowerCase(),
    start: match.index + match[1].length,
  };
}

const props = withDefaults(
  defineProps<{
    tall?: boolean;
    placeholder?: string;
  }>(),
  {
    tall: false,
    placeholder: "Write a message…",
  },
);

const emit = defineEmits<{
  send: [text: string];
}>();

const anchorRef = ref<HTMLElement | null>(null);
const inputRef = ref<HTMLTextAreaElement | null>(null);
const modelBtnRef = ref<HTMLButtonElement | null>(null);

const draft = ref("");
const dismissed = ref(false);
const plusOpen = ref(false);
const modelOpen = ref(false);
const model = ref(MODELS[1]);
const attachments = ref<string[]>([]);
const connected = ref(false);
const activeIdx = ref(0);
const listening = ref(false);
const sweeping = ref(false);
const modelMenuLeft = ref(0);
const modelMenuBottom = ref(0);

let listenTimer: ReturnType<typeof setTimeout> | null = null;
let sweepTimer: ReturnType<typeof setTimeout> | null = null;

const token = computed(() => (dismissed.value ? null : parseToken(draft.value)));
const menu = computed<"at" | "slash" | null>(() =>
  plusOpen.value ? "at" : token.value?.kind ?? null,
);
const query = computed(() => (plusOpen.value ? "" : token.value?.query ?? ""));

const rows = computed(() => {
  if (menu.value === "at") {
    return SOURCES.filter((s) => s.name.toLowerCase().includes(query.value));
  }
  if (menu.value === "slash") {
    return COMMANDS.filter((c) => c.name.slice(1).startsWith(query.value));
  }
  return [];
});

const canSend = computed(() => draft.value.trim().length > 0 || attachments.value.length > 0);

watch([menu, query], () => {
  activeIdx.value = 0;
});

watch(listening, (isListening) => {
  if (listenTimer) {
    clearTimeout(listenTimer);
    listenTimer = null;
  }
  if (isListening) {
    listenTimer = setTimeout(() => {
      draft.value = draft.value ? `${draft.value.trimEnd()} ${DICTATION}` : DICTATION;
      listening.value = false;
      nextTick(() => {
        autoResize();
        inputRef.value?.focus();
      });
    }, 2200);
  }
});

watch(modelOpen, async (open) => {
  if (!open) return;
  await nextTick();
  if (!anchorRef.value || !modelBtnRef.value) return;
  const anchorRect = anchorRef.value.getBoundingClientRect();
  const triggerRect = modelBtnRef.value.getBoundingClientRect();
  modelMenuLeft.value = Math.max(
    0,
    Math.min(triggerRect.left - anchorRect.left, anchorRect.width - 176),
  );
  modelMenuBottom.value = anchorRect.bottom - triggerRect.top + 8;
});

function autoResize() {
  const input = inputRef.value;
  if (!input) return;
  const minHeight = props.tall ? 68 : 28;
  const maxHeight = 120;
  input.style.height = "0px";
  const contentHeight = input.scrollHeight;
  input.style.height = `${Math.min(Math.max(contentHeight, minHeight), maxHeight)}px`;
  input.style.overflowY = contentHeight > maxHeight ? "auto" : "hidden";
}

watch(draft, () => {
  nextTick(autoResize);
});

function celebrate() {
  if (typeof window !== "undefined" && window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
    return;
  }
  sweeping.value = false;
  if (sweepTimer) clearTimeout(sweepTimer);
  requestAnimationFrame(() => {
    sweeping.value = true;
    sweepTimer = setTimeout(() => {
      sweeping.value = false;
    }, 760);
  });
}

function selectModel(next: (typeof MODELS)[number]) {
  model.value = next;
  modelOpen.value = false;
  if (next.key === "sprinkles-5") celebrate();
  inputRef.value?.focus();
}

function closeMenus() {
  plusOpen.value = false;
  modelOpen.value = false;
}

function pickRow(row: { key: string; name: string }) {
  const source = SOURCES.find((s) => s.key === row.key);
  if (source?.attach) {
    attachments.value = [...attachments.value, FILES[attachments.value.length % FILES.length]];
    if (token.value) draft.value = draft.value.slice(0, token.value.start);
  } else if (menu.value === "at") {
    draft.value = `${token.value ? draft.value.slice(0, token.value.start) : draft.value}@${row.name} `;
  } else {
    draft.value = `${token.value ? draft.value.slice(0, token.value.start) : draft.value}${row.name} `;
  }
  plusOpen.value = false;
  dismissed.value = false;
  nextTick(() => {
    autoResize();
    inputRef.value?.focus();
  });
}

function removeAttachment(idx: number) {
  attachments.value = attachments.value.filter((_, j) => j !== idx);
}

function send() {
  if (!canSend.value) return;
  const payload = draft.value.trim() || `Analyze ${attachments.value.join(", ")}`;
  emit("send", payload);
  draft.value = "";
  attachments.value = [];
  closeMenus();
  nextTick(autoResize);
}

function onInput(event: Event) {
  draft.value = (event.target as HTMLTextAreaElement).value;
  dismissed.value = false;
  plusOpen.value = false;
}

function onKeydown(event: KeyboardEvent) {
  if (menu.value && rows.value.length > 0) {
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      const len = rows.value.length;
      activeIdx.value = (activeIdx.value + (event.key === "ArrowDown" ? 1 : len - 1)) % len;
      return;
    }
    if ((event.key === "Enter" && !event.shiftKey && !event.isComposing) || event.key === "Tab") {
      event.preventDefault();
      const target = rows.value[activeIdx.value];
      if (target) pickRow(target);
      return;
    }
  }
  if (event.key === "Escape") {
    dismissed.value = true;
    closeMenus();
    return;
  }
  if (event.key === "Enter" && !event.shiftKey && !event.isComposing) {
    event.preventDefault();
    send();
  }
}

function onDocPointerDown(event: PointerEvent) {
  if (!modelOpen.value && !plusOpen.value) return;
  if (!anchorRef.value?.contains(event.target as Node | null)) {
    closeMenus();
  }
}

onMounted(() => {
  autoResize();
  document.addEventListener("pointerdown", onDocPointerDown);
});

onUnmounted(() => {
  if (listenTimer) clearTimeout(listenTimer);
  if (sweepTimer) clearTimeout(sweepTimer);
  document.removeEventListener("pointerdown", onDocPointerDown);
});
</script>

<template>
  <div ref="anchorRef" data-promptbar class="aui-pb-root">
    <!-- @ / slash popover menu -->
    <div v-if="menu" class="aui-pb-menu" role="listbox">
      <AuiGlideMenu v-if="rows.length > 0" radius="chip" :active-index="activeIdx" gap="0px">
        <button
          v-for="(row, idx) in rows"
          :key="row.key"
          type="button"
          role="option"
          :aria-selected="idx === activeIdx"
          data-menu-row
          class="aui-pb-menu-row"
          @mousedown.prevent
          @mouseenter="activeIdx = idx"
          @click="pickRow(row)"
        >
          <span v-if="menu === 'at'" class="aui-pb-source-icon">
            <!-- Figma -->
            <svg v-if="'brand' in row && row.brand === 'figma'" width="11" height="16" viewBox="0 0 38 57" aria-hidden="true">
              <path d="M9.5 57A9.5 9.5 0 0 0 19 47.5V38H9.5a9.5 9.5 0 0 0 0 19z" fill="#0ACF83" />
              <path d="M0 28.5A9.5 9.5 0 0 1 9.5 19H19v19H9.5A9.5 9.5 0 0 1 0 28.5z" fill="#A259FF" />
              <path d="M0 9.5A9.5 9.5 0 0 1 9.5 0H19v19H9.5A9.5 9.5 0 0 1 0 9.5z" fill="#F24E1E" />
              <path d="M19 0h9.5a9.5 9.5 0 1 1 0 19H19V0z" fill="#FF7262" />
              <path d="M38 28.5a9.5 9.5 0 1 1-19 0 9.5 9.5 0 0 1 19 0z" fill="#1ABCFE" />
            </svg>
            <!-- Slack -->
            <svg v-else-if="'brand' in row && row.brand === 'slack'" width="15" height="15" viewBox="0 0 127 127" aria-hidden="true">
              <path d="M27.2 80c0 7.3-5.9 13.2-13.2 13.2C6.7 93.2.8 87.3.8 80c0-7.3 5.9-13.2 13.2-13.2h13.2V80zm6.6 0c0-7.3 5.9-13.2 13.2-13.2 7.3 0 13.2 5.9 13.2 13.2v33c0 7.3-5.9 13.2-13.2 13.2-7.3 0-13.2-5.9-13.2-13.2V80z" fill="#E01E5A" />
              <path d="M47 27.2c-7.3 0-13.2-5.9-13.2-13.2C33.8 6.7 39.7.8 47 .8c7.3 0 13.2 5.9 13.2 13.2v13.2H47zm0 6.7c7.3 0 13.2 5.9 13.2 13.2 0 7.3-5.9 13.2-13.2 13.2H13.9C6.6 60.3.7 54.4.7 47.1c0-7.3 5.9-13.2 13.2-13.2H47z" fill="#36C5F0" />
              <path d="M99.9 47.1c0-7.3 5.9-13.2 13.2-13.2 7.3 0 13.2 5.9 13.2 13.2 0 7.3-5.9 13.2-13.2 13.2H99.9V47.1zm-6.6 0c0 7.3-5.9 13.2-13.2 13.2-7.3 0-13.2-5.9-13.2-13.2V13.9C66.9 6.6 72.8.7 80.1.7c7.3 0 13.2 5.9 13.2 13.2v33.2z" fill="#2EB67D" />
              <path d="M80.1 99.8c7.3 0 13.2 5.9 13.2 13.2 0 7.3-5.9 13.2-13.2 13.2-7.3 0-13.2-5.9-13.2-13.2V99.8h13.2zm0-6.6c-7.3 0-13.2-5.9-13.2-13.2 0-7.3 5.9-13.2 13.2-13.2h33.1c7.3 0 13.2 5.9 13.2 13.2 0 7.3-5.9 13.2-13.2 13.2H80.1z" fill="#ECB22E" />
            </svg>
            <!-- Gmail -->
            <svg v-else-if="'brand' in row && row.brand === 'gmail'" width="15" height="12" viewBox="0 0 256 193" aria-hidden="true">
              <path d="M58.182 192.05V93.14L27.507 65.077 0 49.504v125.091c0 9.658 7.825 17.455 17.455 17.455h40.727Z" fill="#4285F4" />
              <path d="M197.818 192.05h40.727c9.659 0 17.455-7.826 17.455-17.455V49.505l-31.156 17.837-27.026 25.798v98.91Z" fill="#34A853" />
              <path d="m58.182 93.14-4.174-38.647 4.174-36.989L128 69.868l69.818-52.364 4.669 34.992-4.669 40.644L128 145.504 58.182 93.14Z" fill="#EA4335" />
              <path d="M197.818 17.504V93.14L256 49.504V26.231c0-21.585-24.64-33.89-41.89-20.945l-16.292 12.218Z" fill="#FBBC04" />
              <path d="m0 49.504 26.759 20.07L58.182 93.14V17.504L41.89 5.286C24.61-7.66 0 4.646 0 26.23v23.273Z" fill="#C5221F" />
            </svg>
            <!-- Glyphs -->
            <svg v-else-if="'glyph' in row && row.glyph === 'chart'" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="M4 20V10M10 20V4M16 20v-7M22 20H2" />
            </svg>
            <svg v-else-if="'glyph' in row && row.glyph === 'layers'" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="M12 2 2 7l10 5 10-5-10-5z" />
              <path d="M2 17l10 5 10-5M2 12l10 5 10-5" />
            </svg>
            <svg v-else-if="'glyph' in row && row.glyph === 'globe'" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <circle cx="12" cy="12" r="10" />
              <path d="M2 12h20M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z" />
            </svg>
            <svg v-else width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="m21.4 11.05-9.19 9.19a6 6 0 0 1-8.49-8.49l8.57-8.57A4 4 0 1 1 18 8.84l-8.59 8.57a2 2 0 0 1-2.83-2.83l8.49-8.48" />
            </svg>
          </span>

          <span class="aui-pb-row-name">{{ row.name }}</span>
          <span class="aui-pb-row-desc">{{ row.desc }}</span>

          <span
            v-if="'connect' in row && row.connect"
            role="button"
            tabindex="-1"
            class="aui-pb-connect"
            :class="{ isConnected: connected }"
            @click.stop="connected = !connected"
          >
            {{ connected ? "Connected" : "Connect" }}
          </span>
        </button>
      </AuiGlideMenu>

      <div v-else class="aui-pb-empty">No matches for “{{ query }}”</div>

      <div class="aui-pb-menu-foot">
        {{ menu === "at" ? "Type to search sources & files" : "Type to search commands" }}
      </div>
    </div>

    <!-- Model picker menu -->
    <div
      v-if="modelOpen"
      class="aui-pb-model-menu"
      :style="{ left: `${modelMenuLeft}px`, bottom: `${modelMenuBottom}px` }"
    >
      <AuiGlideMenu radius="chip" gap="0px">
        <button
          v-for="m in MODELS"
          :key="m.key"
          type="button"
          data-menu-row
          class="aui-pb-model-row"
          @mousedown.prevent
          @click="selectModel(m)"
        >
          <span class="aui-pb-model-name">{{ m.name }}</span>
          <span class="aui-pb-model-tag">{{ m.tag }}</span>
          <span class="aui-pb-model-check" :class="{ hidden: m.key !== model.key }">
            <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="M20 6L9 17l-5-5" />
            </svg>
          </span>
        </button>
      </AuiGlideMenu>
    </div>

    <!-- Composer surface -->
    <div class="aui-pb-composer" :class="{ tall }">
      <!-- Sprinkles 5 rainbow sweep overlay -->
      <span v-if="sweeping" aria-hidden="true" class="aui-pb-rainbow" />

      <!-- Attachments row -->
      <div v-if="attachments.length > 0" class="aui-pb-attachments">
        <span v-for="(file, i) in attachments" :key="`${file}-${i}`" class="aui-pb-file-chip">
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" />
            <path d="M14 2v6h6" />
          </svg>
          <span class="aui-pb-file-name">{{ file }}</span>
          <button
            type="button"
            :aria-label="`Remove ${file}`"
            class="aui-pb-file-rm"
            @click="removeAttachment(i)"
          >
            <svg width="10" height="10" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" aria-hidden="true">
              <path d="M18 6L6 18M6 6l12 12" />
            </svg>
          </button>
        </span>
      </div>

      <!-- Controls grid -->
      <div class="aui-pb-grid" :class="{ wide: tall }">
        <textarea
          ref="inputRef"
          :value="draft"
          rows="1"
          :placeholder="listening ? 'Listening…' : placeholder"
          aria-label="Prompt"
          class="aui-pb-textarea"
          :class="{ tall }"
          @input="onInput"
          @keydown="onKeydown"
        />

        <button
          type="button"
          aria-label="Add attachments and sources"
          :aria-expanded="plusOpen"
          class="aui-pb-ctrl-btn aui-pb-plus"
          :class="{ active: plusOpen }"
          @click="modelOpen = false; plusOpen = !plusOpen; inputRef?.focus()"
        >
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
            <path d="M12 5v14M5 12h14" />
          </svg>
        </button>

        <button
          ref="modelBtnRef"
          type="button"
          aria-label="Choose model"
          :aria-expanded="modelOpen"
          class="aui-pb-model-trigger"
          @click="plusOpen = false; modelOpen = !modelOpen"
        >
          <span>{{ model.name }}</span>
          <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="var(--aui-ink-3)" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M6 9l6 6 6-6" />
          </svg>
        </button>

        <button
          type="button"
          :aria-label="listening ? 'Stop dictation' : 'Start dictation'"
          :aria-pressed="listening"
          class="aui-pb-ctrl-btn aui-pb-mic"
          :class="{ listening }"
          @click="listening = !listening"
        >
          <span v-if="listening" class="aui-pb-eq">
            <span
              v-for="bar in 3"
              :key="bar"
              class="aui-pb-eq-bar"
              :style="{ animationDelay: `${(bar - 1) * 150}ms` }"
            />
          </span>
          <svg v-else width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M12 2a3 3 0 0 0-3 3v7a3 3 0 0 0 6 0V5a3 3 0 0 0-3-3z" />
            <path d="M19 10v2a7 7 0 0 1-14 0v-2M12 19v3" />
          </svg>
        </button>

        <button
          type="button"
          aria-label="Send"
          :disabled="!canSend"
          class="aui-pb-send"
          :class="{ ready: canSend }"
          @click="send"
        >
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M12 19V5M5 12l7-7 7 7" />
          </svg>
        </button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.aui-pb-root {
  position: relative;
  width: 100%;
}

.aui-pb-menu {
  position: absolute;
  left: 0;
  right: 0;
  bottom: calc(100% + 8px);
  z-index: 20;
  border-radius: var(--aui-radius-card);
  background: var(--aui-surface);
  padding: 4px;
  box-shadow: var(--aui-shadow-raised);
  animation: aui-pop-in 180ms var(--aui-ease-out-strong) both;
  transform-origin: bottom center;
}

.aui-pb-menu-row {
  position: relative;
  z-index: 10;
  display: flex;
  height: 36px;
  width: 100%;
  align-items: center;
  gap: 10px;
  border-radius: var(--aui-radius-chip);
  padding: 0 8px;
  text-align: left;
}

.aui-pb-source-icon {
  display: flex;
  width: 22px;
  height: 22px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  color: var(--aui-ink-2);
}

.aui-pb-row-name {
  flex-shrink: 0;
  font-size: 12.5px;
  font-weight: 500;
  color: var(--aui-ink);
}

.aui-pb-row-desc {
  min-width: 0;
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 12px;
  color: var(--aui-ink-3);
}

.aui-pb-connect {
  flex-shrink: 0;
  font-size: 12px;
  font-weight: 500;
  color: var(--aui-accent-ink);
  transition: color 100ms ease;
}

.aui-pb-connect:hover {
  text-decoration: underline;
}

.aui-pb-connect.isConnected {
  color: var(--aui-success);
}

.aui-pb-empty {
  display: flex;
  height: 36px;
  align-items: center;
  padding: 0 8px;
  font-size: 12px;
  color: var(--aui-ink-3);
}

.aui-pb-menu-foot {
  margin-top: 4px;
  border-top: 1px solid var(--aui-line);
  padding: 6px 8px 4px;
  font-size: 11px;
  color: var(--aui-ink-3);
}

.aui-pb-model-menu {
  position: absolute;
  z-index: 20;
  width: 176px;
  border-radius: var(--aui-radius-card);
  background: var(--aui-surface);
  padding: 4px;
  box-shadow: var(--aui-shadow-raised);
  animation: aui-pop-in 180ms var(--aui-ease-out-strong) both;
  transform-origin: bottom left;
}

.aui-pb-model-row {
  position: relative;
  z-index: 10;
  display: flex;
  height: 30px;
  width: 100%;
  align-items: center;
  gap: 8px;
  border-radius: var(--aui-radius-chip);
  padding: 0 8px;
  text-align: left;
}

.aui-pb-model-name {
  min-width: 0;
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 12.5px;
  font-weight: 500;
  color: var(--aui-ink);
}

.aui-pb-model-tag {
  flex-shrink: 0;
  font-size: 11px;
  color: var(--aui-ink-3);
}

.aui-pb-model-check {
  flex-shrink: 0;
  color: var(--aui-ink);
}

.aui-pb-model-check.hidden {
  visibility: hidden;
}

.aui-pb-composer {
  position: relative;
  isolation: isolate;
  display: flex;
  flex-direction: column;
  gap: 6px;
  overflow: hidden;
  border-radius: var(--aui-radius-window);
  background: var(--aui-surface);
  padding: 6px;
  box-shadow: var(--aui-shadow-card);
  transition: box-shadow 150ms ease, border-radius 150ms ease;
}

.aui-pb-composer.tall {
  gap: 10px;
  padding: 14px;
  border-radius: var(--aui-radius-composer-tall);
}

.aui-pb-composer:focus-within {
  box-shadow:
    0 0 0 1px var(--aui-line-strong),
    0 4px 12px rgba(0, 0, 0, 0.04);
}

:global(.dark) .aui-pb-composer:focus-within {
  box-shadow:
    0 0 0 1px rgba(255, 255, 255, 0.2),
    0 2px 8px rgba(0, 0, 0, 0.28);
}

.aui-pb-rainbow {
  position: absolute;
  inset: 0;
  z-index: -1;
  pointer-events: none;
  background: linear-gradient(
    90deg,
    transparent 0%,
    rgba(239, 80, 72, 0.5) 16%,
    rgba(239, 126, 60, 0.5) 28%,
    rgba(211, 192, 55, 0.5) 40%,
    rgba(63, 183, 133, 0.5) 52%,
    rgba(82, 179, 209, 0.55) 64%,
    rgba(61, 154, 255, 0.55) 76%,
    rgba(141, 107, 231, 0.5) 88%,
    transparent 100%
  );
  filter: blur(18px);
  animation: aui-rainbow-sweep 740ms var(--aui-ease-link) forwards;
}

.aui-pb-attachments {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  padding: 2px 2px 0;
}

.aui-pb-file-chip {
  display: inline-flex;
  height: 26px;
  align-items: center;
  gap: 6px;
  border-radius: var(--aui-radius-chip);
  background: var(--aui-field);
  padding: 4px 4px 4px 6px;
  font-size: 11.5px;
  color: var(--aui-ink-2);
  box-shadow: var(--aui-shadow-hairline);
  animation: aui-pop-in 200ms var(--aui-ease-out-strong) both;
}

.aui-pb-file-name {
  max-width: 144px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.aui-pb-file-rm {
  margin: -4px 0;
  display: flex;
  width: 22px;
  height: 22px;
  align-items: center;
  justify-content: center;
  border-radius: 5px;
  color: var(--aui-ink-3);
  transition: background-color 100ms ease, color 100ms ease;
}

.aui-pb-file-rm:hover {
  background: var(--aui-line);
  color: var(--aui-ink);
}

.aui-pb-grid {
  display: grid;
  align-items: end;
  column-gap: 4px;
  row-gap: 6px;
  grid-template-columns: 28px minmax(0, 1fr) auto 28px 28px;
}

.aui-pb-grid.wide {
  grid-template-columns: 28px auto minmax(0, 1fr) 28px 28px;
}

.aui-pb-textarea {
  grid-column: 2;
  grid-row: 1;
  min-width: 0;
  width: 100%;
  min-height: 28px;
  padding: 5px 4px;
  resize: none;
  border: 0;
  background: transparent;
  font-size: 13px;
  line-height: 18px;
  color: var(--aui-ink);
  overflow-wrap: anywhere;
}

.aui-pb-textarea.tall {
  grid-column: 1 / -1;
  grid-row: 1;
  min-height: 68px;
  padding: 6px 8px;
  font-size: 14px;
  line-height: 20px;
}

.aui-pb-textarea::placeholder {
  color: var(--aui-ink-3);
}

.aui-pb-ctrl-btn {
  display: flex;
  width: 28px;
  height: 28px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-control);
  color: var(--aui-ink-3);
  transition: background-color 150ms ease, color 150ms ease, transform 150ms ease;
}

.aui-pb-ctrl-btn:hover {
  background: var(--aui-hover);
  color: var(--aui-ink);
}

.aui-pb-ctrl-btn:active {
  transform: scale(0.94);
}

.aui-pb-ctrl-btn.active {
  background: var(--aui-hover);
  color: var(--aui-ink);
}

.aui-pb-plus {
  grid-column: 1;
  grid-row: 1;
}

.aui-pb-grid.wide .aui-pb-plus {
  grid-column: 1;
  grid-row: 2;
}

.aui-pb-model-trigger {
  grid-column: 3;
  grid-row: 1;
  display: inline-flex;
  height: 28px;
  flex-shrink: 0;
  align-items: center;
  gap: 4px;
  border-radius: var(--aui-radius-control);
  padding: 0 6px;
  font-size: 12px;
  font-weight: 500;
  color: var(--aui-ink-2);
  transition: background-color 150ms ease, color 150ms ease;
}

.aui-pb-grid.wide .aui-pb-model-trigger {
  grid-column: 2;
  grid-row: 2;
  justify-self: start;
}

.aui-pb-model-trigger:hover {
  background: var(--aui-hover);
  color: var(--aui-ink);
}

.aui-pb-mic {
  grid-column: 4;
  grid-row: 1;
}

.aui-pb-grid.wide .aui-pb-mic {
  grid-column: 4;
  grid-row: 2;
}

.aui-pb-mic.listening {
  background: var(--aui-accent-tint);
  color: var(--aui-accent-ink);
}

.aui-pb-eq {
  display: flex;
  height: 14px;
  align-items: center;
  gap: 2.5px;
}

.aui-pb-eq-bar {
  width: 2.5px;
  height: 100%;
  border-radius: 9999px;
  background: currentColor;
  animation: aui-eq-bounce 900ms ease-in-out infinite;
}

.aui-pb-send {
  grid-column: 5;
  grid-row: 1;
  display: flex;
  width: 28px;
  height: 28px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-control);
  background: var(--aui-line-strong);
  color: var(--aui-ink-2);
  transition: background-color 200ms ease, color 200ms ease, transform 150ms ease;
}

.aui-pb-grid.wide .aui-pb-send {
  grid-column: 5;
  grid-row: 2;
}

.aui-pb-send.ready {
  background: var(--aui-ink);
  color: var(--aui-surface);
}

.aui-pb-send.ready:active {
  transform: scale(0.94);
}
</style>
