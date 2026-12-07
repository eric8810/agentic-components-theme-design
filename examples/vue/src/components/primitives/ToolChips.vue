<script setup lang="ts">
import { computed, onUnmounted, ref } from "vue";
import type { FileDiffSummary, ToolCallItem } from "../../protocol/types";

const props = defineProps<{
  header: string;
  steps: ToolCallItem[];
  diffs: FileDiffSummary[];
}>();

interface PreviewState {
  path: string;
  x: number;
  top?: number;
  bottom?: number;
  pinned: boolean;
}

const open = ref(true);
const openRows = ref<Record<string, boolean>>({});
const preview = ref<PreviewState | null>(null);
let closeTimer: ReturnType<typeof setTimeout> | null = null;

function toggleRow(id: string) {
  openRows.value = { ...openRows.value, [id]: !openRows.value[id] };
}

function clearCloseTimer() {
  if (closeTimer) {
    clearTimeout(closeTimer);
    closeTimer = null;
  }
}

function computePosition(target: HTMLElement): { x: number; top?: number; bottom?: number } {
  const rect = target.getBoundingClientRect();
  const popoverW = 296;
  const maxLeft = Math.max(12, window.innerWidth - popoverW - 12);
  const x = Math.min(Math.max(12, rect.left), maxLeft);
  const spaceAbove = rect.top;
  const preferAbove = spaceAbove > 170;
  if (preferAbove) {
    return { x, bottom: window.innerHeight - rect.top + 8 };
  }
  return { x, top: rect.bottom + 8 };
}

function openPreview(path: string, event: Event, pin = false) {
  clearCloseTimer();
  const el = event.currentTarget as HTMLElement | null;
  if (!el) return;
  const pos = computePosition(el);
  if (pin && preview.value?.path === path && preview.value.pinned) {
    preview.value = null;
    return;
  }
  preview.value = { path, ...pos, pinned: pin || Boolean(preview.value?.pinned && preview.value.path === path) };
}

function scheduleClose(path: string) {
  clearCloseTimer();
  closeTimer = setTimeout(() => {
    if (preview.value && preview.value.path === path && !preview.value.pinned) {
      preview.value = null;
    }
  }, 140);
}

const activeDiffObj = computed(() =>
  preview.value ? props.diffs.find((d) => d.path === preview.value?.path) ?? null : null,
);

function onWindowKeydown(e: KeyboardEvent) {
  if (e.key === "Escape" && preview.value) {
    preview.value = null;
  }
}

if (typeof window !== "undefined") {
  window.addEventListener("keydown", onWindowKeydown);
}
onUnmounted(() => {
  clearCloseTimer();
  if (typeof window !== "undefined") {
    window.removeEventListener("keydown", onWindowKeydown);
  }
});
</script>

<template>
  <div class="aui-tool-chips">
    <button
      type="button"
      class="aui-run-header"
      :aria-expanded="open"
      @click="open = !open"
    >
      <svg
        width="12"
        height="12"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="2.2"
        stroke-linecap="round"
        stroke-linejoin="round"
        class="aui-run-caret"
        :class="{ closed: !open }"
      >
        <path d="M6 9l6 6 6-6" />
      </svg>
      <span class="tabular-nums">{{ header }}</span>
    </button>

    <div class="aui-run-collapse" :class="{ open }">
      <div class="aui-run-overflow">
        <div class="aui-run-list">
          <div v-for="step in steps" :key="step.id">
            <button
              type="button"
              class="aui-tool-row"
              :class="{ 'is-open': !!openRows[step.id] }"
              :aria-expanded="!!openRows[step.id]"
              @click="toggleRow(step.id)"
            >
              <!-- Baseline hover-swap: tool icon fades out, chevron fades in & rotates -->
              <span class="aui-tool-glyph" aria-hidden="true">
                <svg
                  v-if="step.kind === 'write'"
                  width="13"
                  height="13"
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  stroke-width="1.9"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                  class="aui-tool-kind-ico"
                >
                  <path d="M12 20h9" />
                  <path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z" />
                </svg>
                <svg
                  v-else-if="step.kind === 'run'"
                  width="13"
                  height="13"
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  stroke-width="1.9"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                  class="aui-tool-kind-ico"
                >
                  <polyline points="4 17 10 11 4 5" />
                  <line x1="12" y1="19" x2="20" y2="19" />
                </svg>
                <svg
                  v-else
                  width="13"
                  height="13"
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  stroke-width="1.9"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                  class="aui-tool-kind-ico"
                >
                  <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" />
                  <path d="M14 2v6h6" />
                </svg>
                <svg
                  width="12"
                  height="12"
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  stroke-width="2.2"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                  class="aui-tool-chev"
                  :class="{ open: !!openRows[step.id] }"
                >
                  <path d="M6 9l6 6 6-6" />
                </svg>
              </span>
              <span class="aui-tool-label">{{ step.label }}</span>
              <span class="aui-tool-chip" :class="{ 'font-mono': step.monoChip }">
                {{ step.chip }}
              </span>
            </button>

            <div class="aui-detail-collapse" :class="{ open: !!openRows[step.id] }">
              <div class="aui-run-overflow">
                <div class="aui-tool-detail">
                  <div
                    v-for="line in step.detail"
                    :key="line.text"
                    class="font-mono aui-detail-line"
                    :class="{ add: line.tone === 'add' }"
                  >
                    {{ line.text }}
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>

        <div v-if="diffs.length > 0" class="aui-diff-bar">
          <button
            v-for="d in diffs"
            :key="d.path"
            type="button"
            class="aui-diff-chip font-mono"
            :class="{ active: preview?.path === d.path }"
            :aria-expanded="preview?.path === d.path"
            :aria-label="`Show diff for ${d.path}`"
            @mouseenter="openPreview(d.path, $event, false)"
            @mouseleave="scheduleClose(d.path)"
            @focus="openPreview(d.path, $event, false)"
            @blur="scheduleClose(d.path)"
            @click="openPreview(d.path, $event, true)"
          >
            <span>{{ d.path }}</span>
            <span class="diff-add tabular-nums">+{{ d.add }}</span>
            <span v-if="d.del > 0" class="diff-del tabular-nums">−{{ d.del }}</span>
          </button>
        </div>
      </div>
    </div>

    <!-- Portaled floating diff preview (matches beautiful-ui createPortal z-50 w-72 shadow-overlay) -->
    <Teleport to="body">
      <div
        v-if="preview && activeDiffObj"
        class="aui-diff-portal"
        :style="{
          left: `${preview.x}px`,
          top: preview.top !== undefined ? `${preview.top}px` : undefined,
          bottom: preview.bottom !== undefined ? `${preview.bottom}px` : undefined,
          transformOrigin: preview.top === undefined ? 'bottom left' : 'top left',
        }"
        @mouseenter="clearCloseTimer"
        @mouseleave="scheduleClose(preview.path)"
      >
        <div class="aui-diff-preview-head font-mono">
          <span class="aui-diff-path">{{ activeDiffObj.path }}</span>
          <span class="tabular-nums aui-diff-counts">
            <span class="diff-add">+{{ activeDiffObj.add }}</span>
            <span v-if="activeDiffObj.del > 0" class="diff-del"> −{{ activeDiffObj.del }}</span>
          </span>
        </div>
        <div class="aui-diff-preview-body font-mono">
          <div
            v-for="(line, idx) in activeDiffObj.lines"
            :key="idx"
            class="aui-diff-line"
            :class="`tone-${line.tone}`"
          >
            <span class="aui-diff-sigil">{{ line.tone === "add" ? "+" : line.tone === "del" ? "−" : " " }}</span>
            <span class="aui-diff-code">{{ line.text }}</span>
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>

<style scoped>
.aui-tool-chips {
  max-width: 440px;
}
.aui-run-header {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  margin: 0 -6px;
  padding: 4px 6px;
  border-radius: var(--aui-radius-control);
  font-size: 12.5px;
  color: var(--aui-ink-2);
  transition: background-color 100ms ease;
}
.aui-run-header:hover {
  background: var(--aui-hover-strong);
}
.aui-run-caret {
  transition: transform 200ms ease;
}
.aui-run-caret.closed {
  transform: rotate(-90deg);
}
.aui-run-collapse,
.aui-detail-collapse {
  display: grid;
  grid-template-rows: 0fr;
  opacity: 0;
  transition: grid-template-rows 280ms var(--aui-ease-out-strong), opacity 240ms ease;
}
.aui-run-collapse.open,
.aui-detail-collapse.open {
  grid-template-rows: 1fr;
  opacity: 1;
}
.aui-run-overflow {
  overflow: hidden;
  margin: 0 -4px;
  padding: 0 6px 2px;
}
.aui-run-list {
  margin-top: 6px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.aui-tool-row {
  display: flex;
  width: calc(100% + 6px);
  margin: 0 -3px;
  height: 28px;
  align-items: center;
  gap: 8px;
  border-radius: var(--aui-radius-control);
  padding: 0 3px;
  text-align: left;
  transition: background-color 100ms ease;
}
.aui-tool-row:hover {
  background: var(--aui-hover-strong);
}
.aui-tool-glyph {
  position: relative;
  display: inline-flex;
  width: 16px;
  height: 16px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  color: var(--aui-ink-3);
}
.aui-tool-kind-ico {
  transition: opacity 100ms ease;
}
.aui-tool-row:hover .aui-tool-kind-ico,
.aui-tool-row.is-open .aui-tool-kind-ico {
  opacity: 0;
}
.aui-tool-chev {
  position: absolute;
  opacity: 0;
  transform: rotate(-90deg);
  transition: opacity 150ms ease, transform 150ms ease;
}
.aui-tool-row:hover .aui-tool-chev,
.aui-tool-row.is-open .aui-tool-chev {
  opacity: 1;
}
.aui-tool-chev.open {
  transform: rotate(0deg);
}
.aui-tool-label {
  flex-shrink: 0;
  font-size: 12.5px;
  font-weight: 500;
  color: var(--aui-ink);
}
.aui-tool-chip {
  display: inline-flex;
  height: 22px;
  min-width: 0;
  flex: 1;
  align-items: center;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  border-radius: var(--aui-radius-chip);
  background: var(--aui-field);
  padding: 0 6px;
  font-size: 11.5px;
  color: var(--aui-ink-2);
  box-shadow: var(--aui-shadow-hairline);
}
.aui-tool-detail {
  margin: 2px 0 4px 10px;
  border-left: 1px solid var(--aui-line);
  padding: 2px 0 2px 14px;
}
.aui-detail-line {
  font-size: 11.5px;
  line-height: 1.6;
  color: var(--aui-ink-2);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.aui-detail-line.add { color: var(--aui-success); }
.aui-diff-bar {
  margin-top: 10px;
  padding-top: 10px;
  border-top: 1px solid var(--aui-line);
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
.aui-diff-chip {
  display: inline-flex;
  height: 28px;
  align-items: center;
  gap: 8px;
  border-radius: var(--aui-radius-chip);
  background: var(--aui-surface);
  padding: 0 8px;
  font-size: 11.5px;
  color: var(--aui-ink);
  box-shadow: var(--aui-shadow-btn);
  transition: background-color 100ms ease;
}
.aui-diff-chip:hover,
.aui-diff-chip.active {
  background: var(--aui-hover);
}
.diff-add { color: var(--aui-success); }
.diff-del { color: var(--aui-danger); }
</style>

<style>
.aui-diff-portal {
  position: fixed;
  z-index: 50;
  width: 296px;
  overflow: hidden;
  border-radius: var(--aui-radius-card);
  background: var(--aui-surface);
  box-shadow: var(--aui-shadow-overlay);
  animation: aui-pop-in 160ms var(--aui-ease-out-strong) both;
}
.aui-diff-portal .aui-diff-preview-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 6px 10px;
  border-bottom: 1px solid var(--aui-line);
  font-size: 11px;
  color: var(--aui-ink-2);
}
.aui-diff-portal .aui-diff-path {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.aui-diff-portal .aui-diff-counts {
  flex-shrink: 0;
}
.aui-diff-portal .diff-add { color: var(--aui-success); }
.aui-diff-portal .diff-del { color: var(--aui-danger); }
.aui-diff-portal .aui-diff-preview-body {
  padding: 4px 0;
  font-size: 11px;
  line-height: 1.8;
}
.aui-diff-portal .aui-diff-line {
  display: flex;
  gap: 8px;
  padding: 0 10px;
  white-space: pre;
  color: var(--aui-ink-2);
}
.aui-diff-portal .aui-diff-line.tone-add { background: var(--aui-success-tint); color: var(--aui-success); }
.aui-diff-portal .aui-diff-line.tone-del { background: var(--aui-danger-tint); color: var(--aui-danger); }
.aui-diff-portal .aui-diff-sigil { width: 10px; flex-shrink: 0; user-select: none; }
.aui-diff-portal .aui-diff-code { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
</style>
