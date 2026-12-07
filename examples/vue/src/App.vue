<script setup lang="ts">
import { nextTick, onMounted, onUnmounted, ref } from "vue";
import { useTheme } from "./composables/useTheme";
import type {
  ApprovalQuestion,
  CitationSource,
  FileDiffSummary,
  TaskItem,
  ToolCallItem,
  TraceRow,
} from "./protocol/types";
import AuiButton from "./components/atoms/AuiButton.vue";
import AuiChip from "./components/atoms/AuiChip.vue";
import AuiEntityChip from "./components/atoms/AuiEntityChip.vue";
import AuiGlideMenu from "./components/atoms/AuiGlideMenu.vue";
import AuiStatusPill from "./components/atoms/AuiStatusPill.vue";
import AuiSwitch from "./components/atoms/AuiSwitch.vue";
import AuiThemeToggle from "./components/atoms/AuiThemeToggle.vue";
import ApprovalCard from "./components/primitives/ApprovalCard.vue";
import LoadingState from "./components/primitives/LoadingState.vue";
import PromptBar from "./components/primitives/PromptBar.vue";
import StreamingText from "./components/primitives/StreamingText.vue";
import TaskRows from "./components/primitives/TaskRows.vue";
import ThinkingState from "./components/primitives/ThinkingState.vue";
import ToolChips from "./components/primitives/ToolChips.vue";

interface Turn {
  id: number;
  role: "user" | "assistant";
  text?: string;
  loading?: boolean;
  trace?: { status: "active" | "settled"; rows: TraceRow[] };
  tools?: { header: string; steps: ToolCallItem[]; diffs: FileDiffSummary[] };
  approval?: ApprovalQuestion[];
  streamText?: string;
  streaming?: boolean;
  sources?: CitationSource[];
  followUps?: string[];
}

const { appearance, setAppearance } = useTheme();
const sidebarCollapsed = ref(false);
const sidePaneOpen = ref(true);
const taskVariant = ref<"List" | "Capsules">("List");
const groundingEnabled = ref(true);
const activeSession = ref("Token Architecture Audit");

// Dynamic composer height & Pin-to-Bottom scroll refs
const threadScrollRef = ref<HTMLElement | null>(null);
const threadColRef = ref<HTMLElement | null>(null);
const composerDockRef = ref<HTMLElement | null>(null);
const composerH = ref(116);
let pinnedToBottom = false;
let composerRo: ResizeObserver | null = null;
let contentRo: ResizeObserver | null = null;
let contentMo: MutationObserver | null = null;
let pinRaf = 0;

const SESSIONS = [
  "Token Architecture Audit",
  "Approval Flow Prototype",
  "Cross-Engine Diff Review",
];

const SAMPLE_SOURCES: CitationSource[] = [
  { id: "tokens", name: "Core DTCG Tokens", domain: "tokens/core.json", href: "#", color: "#0285ff" },
  { id: "shadows", name: "Elevation Fallbacks", domain: "tokens/shadows.json", href: "#", color: "#199a4d" },
  { id: "proto", name: "Agent UI Protocol", domain: "schemas/agent-protocol", href: "#", color: "#ef720d" },
];

const SAMPLE_TOOLS: ToolCallItem[] = [
  {
    id: "t1",
    kind: "read",
    label: "Read tokens",
    chip: "tokens/theme.dark.tokens.json",
    monoChip: true,
    detail: [
      { text: "Loaded 30 semantic OKLCH / sRGB / HSLA tokens" },
      { text: "Verified dark surface ladder monotonicity" },
    ],
  },
  {
    id: "t2",
    kind: "write",
    label: "Compile theme",
    chip: "examples/vue/src/theme/tokens.gen.css",
    monoChip: true,
    detail: [
      { text: "+ --aui-surface: oklch(0.26 0.006 271.191);", tone: "add" },
      { text: "+ --aui-radius-card: 10px;", tone: "add" },
    ],
  },
];

const SAMPLE_DIFFS: FileDiffSummary[] = [
  {
    path: "tokens.gen.css",
    add: 18,
    del: 2,
    lines: [
      { text: ".dark {", tone: "ctx" },
      { text: "  --aui-card-ring: rgba(0,0,0,0.2);", tone: "del" },
      { text: "  --aui-shadow-card: 0 0 0 1px rgba(255,255,255,0.11);", tone: "add" },
      { text: "}", tone: "ctx" },
    ],
  },
];

const SAMPLE_APPROVAL: ApprovalQuestion[] = [
  {
    id: "q1",
    prompt: "Which target should receive the next token export?",
    mode: "single",
    options: ["Vue 3 + CSS Variables", "Go MyGo Native GPU", "Rust NSH Multi-Backend"],
  },
  {
    id: "q2",
    prompt: "Enable cross-platform guardrails?",
    mode: "multiple",
    options: ["Dark specular hairline rings", "1–2 layer GPU shadow fallback", "IME-safe Enter submit"],
  },
];

const SIDE_TASKS = ref<TaskItem[]>([
  {
    id: "k1",
    label: "Compile DTCG tokens",
    metric: "3 targets",
    status: "completed",
    details: [
      { label: "Vue CSS + TS", meta: "100%" },
      { label: "MyGo ui.Oklch", meta: "100%" },
    ],
  },
  {
    id: "k2",
    label: "Validate dark-mode contrast",
    metric: "30 pairs",
    step: 2,
    status: "running",
    details: [
      { label: "ink.primary on page", meta: "14.2:1" },
      { label: "accent.ink on tint", meta: "6.4:1" },
    ],
  },
  {
    id: "k3",
    label: "Verify TUI fallback",
    metric: "NSH cells",
    step: 3,
    status: "pending",
    details: [{ label: "Braille spinner + box borders", meta: "queued" }],
  },
]);

let nextId = 3;
const turns = ref<Turn[]>([
  { id: 1, role: "user", text: "Audit our AUI tokens and stage a cross-platform approval check." },
  {
    id: 2,
    role: "assistant",
    trace: {
      status: "settled",
      rows: [
        { id: "r1", primary: "Validated W3C DTCG tokens", secondary: "5 files", status: "done" },
        { id: "r2", primary: "Checked elevation ring inversion", secondary: "light ↔ dark", mono: true, status: "done" },
        { id: "r3", primary: "Compiled Vue stylesheet", secondary: "tokens.gen.css", mono: true, status: "done", add: 18, del: 2 },
      ],
    },
    streamText:
      "All cool-slate surfaces, solid hairline borders, tight 6/8/10/14px radii, and dark-mode specular elevation rings are live from the single-source JSON tokens.",
    streaming: false,
    sources: SAMPLE_SOURCES,
    followUps: [
      "/diff Inspect staged tool calls & file diff",
      "/approve Launch HITL confirmation card",
    ],
    tools: {
      header: "2 tool calls, 1 staged diff",
      steps: SAMPLE_TOOLS,
      diffs: SAMPLE_DIFFS,
    },
    approval: SAMPLE_APPROVAL,
  },
]);

function scrollToBottom(smooth = false) {
  const el = threadScrollRef.value;
  if (!el) return;
  el.scrollTo({ top: el.scrollHeight, behavior: smooth ? "smooth" : "auto" });
}

function schedulePin() {
  if (!pinnedToBottom) return;
  cancelAnimationFrame(pinRaf);
  pinRaf = requestAnimationFrame(() => scrollToBottom(false));
}

function onThreadScroll() {
  const el = threadScrollRef.value;
  if (!el) return;
  pinnedToBottom = el.scrollHeight - el.scrollTop - el.clientHeight < 120;
}

onMounted(() => {
  if (composerDockRef.value && typeof ResizeObserver !== "undefined") {
    const measure = () => {
      if (composerDockRef.value) composerH.value = composerDockRef.value.offsetHeight;
    };
    measure();
    composerRo = new ResizeObserver(measure);
    composerRo.observe(composerDockRef.value);
  }
  if (threadColRef.value && typeof ResizeObserver !== "undefined") {
    contentRo = new ResizeObserver(schedulePin);
    contentRo.observe(threadColRef.value);
  }
  if (threadColRef.value && typeof MutationObserver !== "undefined") {
    contentMo = new MutationObserver(schedulePin);
    contentMo.observe(threadColRef.value, {
      childList: true,
      subtree: true,
      attributes: true,
      attributeFilter: ["style"],
    });
  }
});

onUnmounted(() => {
  composerRo?.disconnect();
  contentRo?.disconnect();
  contentMo?.disconnect();
  cancelAnimationFrame(pinRaf);
});

function handleSend(payload: { text: string; model: string }) {
  pinnedToBottom = true;
  turns.value.push({ id: ++nextId, role: "user", text: payload.text });
  const replyId = ++nextId;
  const reply: Turn = {
    id: replyId,
    role: "assistant",
    loading: true,
  };
  turns.value.push(reply);
  nextTick(() => scrollToBottom(true));

  setTimeout(() => {
    const target = turns.value.find((t) => t.id === replyId);
    if (!target) return;
    target.loading = false;
    target.trace = {
      status: "active",
      rows: [
        { id: `tr-${replyId}-1`, primary: `Routed via ${payload.model}`, status: "done" },
        { id: `tr-${replyId}-2`, primary: "Checked AUI protocol schema", secondary: "Draft 2020-12", mono: true, status: "running" },
      ],
    };
    if (payload.text.includes("/approve")) {
      target.streamText = "Before applying the multi-target export, please confirm these deployment options:";
      target.streaming = true;
      target.approval = SAMPLE_APPROVAL;
    } else if (payload.text.includes("/diff")) {
      target.streamText = "Staged changes are ready below. Hover or click any file chip to inspect the floating diff preview.";
      target.streaming = true;
      target.tools = { header: "2 tool calls, 1 staged diff", steps: SAMPLE_TOOLS, diffs: SAMPLE_DIFFS };
    } else {
      target.streamText = `Processed "${payload.text}" on ${payload.model} using AUI tokens (cool blue-tinted neutrals, solid hairlines, and concentric 6/8/10/14px radii).`;
      target.streaming = true;
      target.sources = SAMPLE_SOURCES;
      target.followUps = ["/approve Confirm next target", "/diff Show staged token diff"];
    }
    setTimeout(() => {
      const doneTurn = turns.value.find((t) => t.id === replyId);
      if (!doneTurn) return;
      doneTurn.streaming = false;
      if (doneTurn.trace) {
        doneTurn.trace.status = "settled";
        doneTurn.trace.rows = doneTurn.trace.rows.map((r) => ({ ...r, status: "done" }));
      }
    }, 900);
  }, 650);
}

function handleRetry(turnId: number) {
  const target = turns.value.find((t) => t.id === turnId);
  if (!target || !target.streamText) return;
  target.streaming = true;
  setTimeout(() => {
    target.streaming = false;
  }, 900);
}

function handleApprovalSubmitted() {
  SIDE_TASKS.value[1].status = "completed";
  SIDE_TASKS.value[2].status = "running";
}
</script>

<template>
  <main class="aui-shell">
    <!-- Persistent 224px tree clipped by 52px collapsed rail (icons stay locked at x=26) -->
    <aside class="aui-sidebar" :class="{ collapsed: sidebarCollapsed }">
      <div class="aui-sidebar-inner">
        <div class="aui-sidebar-head">
          <div class="aui-brand" :class="{ hidden: sidebarCollapsed }">
            <span class="aui-brand-mark">A</span>
            <span class="aui-brand-name">Agentic UI</span>
          </div>
          <button
            type="button"
            class="aui-icon-btn aui-collapse-btn"
            :aria-label="sidebarCollapsed ? 'Expand sidebar' : 'Collapse sidebar'"
            @click="sidebarCollapsed = !sidebarCollapsed"
          >
            {{ sidebarCollapsed ? "→" : "←" }}
          </button>
        </div>

        <AuiGlideMenu strong radius="control" class="aui-nav-group">
          <button
            v-for="s in SESSIONS"
            :key="s"
            type="button"
            data-menu-row
            class="aui-nav-row"
            :class="{ active: activeSession === s }"
            :title="sidebarCollapsed ? s : undefined"
            @click="activeSession = s"
          >
            <span class="aui-nav-icon">◈</span>
            <span class="aui-nav-copy">{{ s }}</span>
          </button>
        </AuiGlideMenu>

        <div class="aui-sidebar-foot">
          <AuiThemeToggle
            :model-value="appearance"
            :compact="sidebarCollapsed"
            @update:model-value="setAppearance"
          />
        </div>
      </div>
    </aside>

    <!-- Primary rounded window pane -->
    <section class="aui-window-pane aui-main-pane">
      <header class="aui-tabbar">
        <div class="aui-tab is-active">
          <span class="aui-tab-title">{{ activeSession }}</span>
        </div>
        <AuiChip tone="accent">Vue 3</AuiChip>
        <div class="aui-tabbar-right">
          <LoadingState label="Live" variant="Drive" class="aui-tab-status" />
          <AuiButton variant="secondary" size="xs" @click="sidePaneOpen = !sidePaneOpen">
            {{ sidePaneOpen ? "Hide Pane" : "Show Pane" }}
          </AuiButton>
        </div>
      </header>

      <div ref="threadScrollRef" class="aui-thread-scroll" @scroll.passive="onThreadScroll">
        <div
          ref="threadColRef"
          class="aui-thread-col"
          :style="{ paddingBottom: `${composerH + 24}px` }"
        >
          <div v-for="turn in turns" :key="turn.id" class="aui-turn">
            <div v-if="turn.role === 'user'" class="aui-user-row">
              <div class="aui-user-bubble">{{ turn.text }}</div>
            </div>

            <article v-else class="aui-assistant-turn">
              <LoadingState v-if="turn.loading" label="Running AUI pipeline" variant="Dots" />
              <template v-else>
                <ThinkingState
                  v-if="turn.trace"
                  :status="turn.trace.status"
                  :rows="turn.trace.rows"
                  :default-expanded="turn.trace.status === 'active'"
                  done-label="Thought for 2.1 seconds"
                />
                <StreamingText
                  v-if="turn.streamText"
                  :text="turn.streamText"
                  :streaming="turn.streaming"
                  :sources="turn.sources"
                  :follow-ups="turn.followUps"
                  @follow-up="(q) => handleSend({ text: q, model: 'AUI Pro' })"
                  @retry="handleRetry(turn.id)"
                />
                <ToolChips
                  v-if="turn.tools"
                  :header="turn.tools.header"
                  :steps="turn.tools.steps"
                  :diffs="turn.tools.diffs"
                />
                <ApprovalCard
                  v-if="turn.approval"
                  :questions="turn.approval"
                  @submitted="handleApprovalSubmitted"
                />
              </template>
            </article>
          </div>
        </div>
      </div>

      <div
        class="aui-composer-fade"
        aria-hidden="true"
        :style="{ height: `${composerH + 20}px` }"
      />
      <div ref="composerDockRef" class="aui-composer-dock">
        <div class="aui-composer-inner">
          <PromptBar @send="handleSend" />
        </div>
      </div>
    </section>

    <!-- Right-hand 360px Artifact Side Pane -->
    <aside v-if="sidePaneOpen" class="aui-window-pane aui-side-pane">
      <header class="aui-side-head">
        <span class="aui-side-title">Tasks &amp; Foundations</span>
        <AuiButton
          variant="quiet"
          size="xs"
          @click="taskVariant = taskVariant === 'List' ? 'Capsules' : 'List'"
        >
          {{ taskVariant }}
        </AuiButton>
      </header>

      <div class="aui-side-body">
        <TaskRows :tasks="SIDE_TASKS" :variant="taskVariant" />

        <div class="aui-card aui-atoms-card">
          <div class="aui-card-bar aui-atoms-head">
            <span class="aui-atoms-title">AUI Atoms</span>
            <AuiEntityChip name="Cool Slate" color="#0285ff" />
          </div>
          <div class="aui-card-pad aui-atoms-body">
            <div class="aui-pill-row">
              <AuiStatusPill tone="success">Completed</AuiStatusPill>
              <AuiStatusPill tone="warning">Review</AuiStatusPill>
              <AuiStatusPill tone="danger">Failed</AuiStatusPill>
              <AuiStatusPill tone="accent">Active</AuiStatusPill>
            </div>
            <div class="aui-btn-row">
              <AuiButton variant="primary" size="sm">Primary</AuiButton>
              <AuiButton variant="accent" size="sm">Accent</AuiButton>
              <AuiButton variant="secondary" size="sm">Secondary</AuiButton>
              <AuiButton variant="ghost" size="sm">Ghost</AuiButton>
            </div>
            <div class="aui-kv-row">
              <span class="aui-kv-label">Grounding</span>
              <AuiSwitch v-model="groundingEnabled" label="Toggle grounding" />
            </div>
            <div class="aui-kv-row">
              <span class="aui-kv-label">Radii scale</span>
              <span class="font-mono tabular-nums aui-kv-val">6 / 8 / 10 / 14</span>
            </div>
          </div>
        </div>
      </div>
    </aside>
  </main>
</template>

<style scoped>
.aui-shell {
  display: flex;
  height: 100dvh;
  background: var(--aui-canvas);
  padding: 10px 10px 10px 0;
  gap: 10px;
}
.aui-sidebar {
  width: 224px;
  flex-shrink: 0;
  overflow: hidden;
  transition: width 280ms var(--aui-ease-link);
}
.aui-sidebar.collapsed {
  width: 52px;
}
.aui-sidebar-inner {
  display: flex;
  width: 224px;
  height: 100%;
  flex-direction: column;
  padding: 2px 8px 8px;
}
.aui-sidebar-head {
  position: relative;
  display: flex;
  height: 40px;
  align-items: center;
  justify-content: space-between;
  padding: 0 4px;
  margin-bottom: 8px;
}
.aui-brand {
  display: flex;
  align-items: center;
  gap: 8px;
  transition: opacity 180ms ease, transform 240ms var(--aui-ease-link);
}
.aui-brand.hidden {
  opacity: 0;
  transform: translateX(-8px);
  pointer-events: none;
}
.aui-collapse-btn {
  transition: transform 280ms var(--aui-ease-link), background-color 100ms ease, color 100ms ease;
}
.aui-sidebar.collapsed .aui-collapse-btn {
  position: absolute;
  left: 4px;
}
.aui-brand-mark {
  display: inline-flex;
  width: 22px;
  height: 22px;
  align-items: center;
  justify-content: center;
  border-radius: 6px;
  background: var(--aui-ink);
  color: var(--aui-on-primary);
  font-size: 11px;
  font-weight: 600;
}
.aui-brand-name {
  font-size: 13.5px;
  font-weight: 600;
  color: var(--aui-ink);
  white-space: nowrap;
}
.aui-nav-group {
  flex: 1;
}
.aui-nav-row {
  position: relative;
  z-index: 1;
  display: flex;
  height: 32px;
  width: 208px;
  align-items: center;
  gap: 8px;
  border-radius: var(--aui-radius-control);
  padding: 0 8px;
  text-align: left;
  color: var(--aui-ink-2);
  overflow: hidden;
  transition:
    width 280ms var(--aui-ease-link),
    color 120ms ease,
    background-color 120ms ease;
}
.aui-sidebar.collapsed .aui-nav-row {
  width: 36px;
}
.aui-nav-row.active {
  background: var(--aui-hover-strong);
  color: var(--aui-ink);
}
/* Suppress static active pill while GlideMenu hover highlight is active (no double highlight) */
.aui-nav-group.is-gliding .aui-nav-row.active {
  background: transparent;
}
.aui-nav-icon {
  display: inline-flex;
  width: 20px;
  justify-content: center;
  flex-shrink: 0;
}
.aui-nav-copy {
  font-size: 13px;
  font-weight: 500;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  transition: opacity 180ms ease, transform 240ms var(--aui-ease-link);
}
.aui-sidebar.collapsed .aui-nav-copy {
  opacity: 0;
  transform: translateX(-8px);
  pointer-events: none;
}
.aui-sidebar-foot {
  border-top: 1px solid var(--aui-line);
  padding-top: 10px;
  width: 208px;
  display: flex;
  justify-content: center;
  transition: width 280ms var(--aui-ease-link);
}
.aui-sidebar.collapsed .aui-sidebar-foot {
  width: 36px;
}
.aui-window-pane {
  display: flex;
  flex-direction: column;
  overflow: hidden;
  border-radius: var(--aui-radius-window);
  border: 1px solid var(--aui-line);
  background: var(--aui-page);
}
.aui-main-pane {
  position: relative;
  flex: 1;
  min-width: 0;
}
.aui-side-pane {
  width: 360px;
  flex-shrink: 0;
}
.aui-tabbar,
.aui-side-head {
  display: flex;
  height: 44px;
  flex-shrink: 0;
  align-items: center;
  gap: 8px;
  border-bottom: 1px solid var(--aui-line);
  padding: 0 12px;
}
.aui-side-head {
  justify-content: space-between;
}
.aui-side-title {
  font-size: 13px;
  font-weight: 600;
  color: var(--aui-ink);
}
.aui-tab {
  display: flex;
  width: 176px;
  height: 28px;
  align-items: center;
  border-radius: 7px;
  padding: 0 10px;
  font-size: 12.5px;
  font-weight: 500;
  background: var(--aui-hover-strong);
  color: var(--aui-ink);
}
.aui-tab-title {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.aui-tabbar-right {
  margin-left: auto;
  display: flex;
  align-items: center;
  gap: 12px;
}
.aui-tab-status {
  transform: scale(0.92);
  transform-origin: right center;
}
.aui-thread-scroll {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  overscroll-behavior: contain;
  padding: 16px 24px 0;
}
.aui-thread-col {
  max-width: 720px;
  margin: 0 auto;
  display: flex;
  flex-direction: column;
  gap: 14px;
}
.aui-user-row {
  display: flex;
  justify-content: flex-end;
  padding-left: 48px;
}
.aui-user-bubble {
  border-radius: 12px;
  background: var(--aui-field);
  padding: 8px 14px;
  font-size: 13px;
  color: var(--aui-ink);
  box-shadow: var(--aui-shadow-hairline);
}
.aui-assistant-turn {
  display: flex;
  flex-direction: column;
  gap: 11px;
}
.aui-composer-fade {
  pointer-events: none;
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  background: linear-gradient(to top, var(--aui-page) 64%, transparent);
}
.aui-composer-dock {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  padding: 0 24px 14px;
}
.aui-composer-inner {
  max-width: 720px;
  margin: 0 auto;
}
.aui-side-body {
  flex: 1;
  overflow-y: auto;
  padding: 14px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}
.aui-atoms-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
}
.aui-atoms-title {
  font-size: 13px;
  font-weight: 600;
  color: var(--aui-ink);
}
.aui-atoms-body {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.aui-pill-row,
.aui-btn-row {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
.aui-kv-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding-top: 8px;
  border-top: 1px solid var(--aui-line);
}
.aui-kv-label { font-size: 13px; color: var(--aui-ink-2); }
.aui-kv-val { font-size: 12.5px; font-weight: 500; color: var(--aui-ink); }
</style>
