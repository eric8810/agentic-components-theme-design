<script setup lang="ts">
import { computed, nextTick, onUnmounted, ref, watch } from "vue";
import { useTheme } from "./composables/useTheme";
import {
  RECENTS,
  SCENARIOS,
  SPREADSHEET_VIEWS,
  SUGGESTION_POOL,
  matchScenario,
  type Chat,
  type Msg,
  type ScenarioId,
} from "./data/scenarios";
import AssistantResponse from "./components/harness/AssistantResponse.vue";
import EmptyState from "./components/harness/EmptyState.vue";
import PaneBody from "./components/harness/PaneBody.vue";
import PropertyConfig from "./components/harness/PropertyConfig.vue";
import UseThisModal from "./components/harness/UseThisModal.vue";
import BrowserPane from "./components/harness/scenarios/BrowserPane.vue";
import ContextCards from "./components/primitives/ContextCards.vue";
import PromptBar from "./components/primitives/PromptBar.vue";
import RecordsTable from "./components/primitives/RecordsTable.vue";
import SidebarNav from "./components/primitives/SidebarNav.vue";
import TaskRows from "./components/primitives/TaskRows.vue";

const { appearance, setAppearance } = useTheme();

const chats = ref<Chat[]>([{ id: 1, title: null, messages: [] }]);
const activeId = ref(1);
const offset = ref(0);
const propView = ref<string | null>(null);
const useOpen = ref(false);
const closedPaneId = ref(0);
const replay = ref<Record<number, number>>({});

let chatIdCounter = 1;
let msgIdCounter = 0;

const scrollRef = ref<HTMLElement | null>(null);
const composerRef = ref<HTMLElement | null>(null);
const composerH = ref(150);

const chat = computed(() => chats.value.find((c) => c.id === activeId.value) ?? chats.value[0]);
const active = computed(() => chat.value.messages.length > 0);

const lastPaneMsg = computed(() => {
  const msgs = chat.value.messages;
  for (let i = msgs.length - 1; i >= 0; i -= 1) {
    const m = msgs[i];
    if (m.role === "assistant" && SCENARIOS[m.scenarioId].hasPane) {
      return m;
    }
  }
  return null;
});

const paneMsg = computed(() =>
  lastPaneMsg.value && lastPaneMsg.value.id !== closedPaneId.value ? lastPaneMsg.value : null,
);
const paneScenario = computed(() =>
  paneMsg.value ? SCENARIOS[paneMsg.value.scenarioId] : null,
);

const workspaceMsg = computed(() => {
  const msgs = chat.value.messages;
  for (let i = msgs.length - 1; i >= 0; i -= 1) {
    const m = msgs[i];
    if (m.role === "assistant" && SCENARIOS[m.scenarioId].hasWorkspace) {
      return m;
    }
  }
  return null;
});

const workspaceScenario = computed(() =>
  workspaceMsg.value ? SCENARIOS[workspaceMsg.value.scenarioId] : null,
);

function appendExchange(target: Chat, text: string, scenarioId: ScenarioId): Chat {
  const userMsg: Msg = { id: (msgIdCounter += 1), role: "user", text };
  const asstMsg: Msg = { id: (msgIdCounter += 1), role: "assistant", scenarioId };
  return {
    ...target,
    title: target.title ?? (text.length > 30 ? `${text.slice(0, 30).trimEnd()}…` : text),
    messages: [...target.messages, userMsg, asstMsg],
  };
}

function send(text: string, scenarioId: ScenarioId) {
  chats.value = chats.value.map((c) =>
    c.id === chat.value.id ? appendExchange(c, text, scenarioId) : c,
  );
}

function handleFollowUp(text: string) {
  send(text, matchScenario(text));
}

function pickRecent(scenarioId: ScenarioId, label: string, prompt = label) {
  const existing = chats.value.find((c) => c.title === label);
  if (existing) {
    if (prompt !== label) {
      chats.value = chats.value.map((c) =>
        c.id === existing.id
          ? {
              ...c,
              messages: c.messages.map((m) =>
                m.role === "user" && m.text === label ? { ...m, text: prompt } : m,
              ),
            }
          : c,
      );
    }
    activeId.value = existing.id;
    closedPaneId.value = 0;
    replay.value = { ...replay.value, [existing.id]: (replay.value[existing.id] ?? 0) + 1 };
    return;
  }

  if (chat.value.messages.length === 0) {
    chats.value = chats.value.map((c) =>
      c.id === chat.value.id ? appendExchange({ ...c, title: label }, prompt, scenarioId) : c,
    );
    return;
  }

  const id = (chatIdCounter += 1);
  chats.value = [
    ...chats.value,
    appendExchange({ id, title: label, messages: [] }, prompt, scenarioId),
  ];
  activeId.value = id;
}

function newChat() {
  const id = (chatIdCounter += 1);
  chats.value = [...chats.value, { id, title: null, messages: [] }];
  activeId.value = id;
}

function closeChat(id: number) {
  const remaining = chats.value.filter((c) => c.id !== id);
  if (remaining.length === 0) {
    const nid = (chatIdCounter += 1);
    chats.value = [{ id: nid, title: null, messages: [] }];
    activeId.value = nid;
    return;
  }
  chats.value = remaining;
  if (id === activeId.value) {
    activeId.value = remaining[remaining.length - 1].id;
  }
}

function shuffleSuggestions() {
  offset.value = (offset.value + 3) % SUGGESTION_POOL.length;
}

function stepSpreadsheetView(dir: -1 | 1) {
  const idx = SPREADSHEET_VIEWS.findIndex((v) => v.name === propView.value);
  const next = (idx + dir + SPREADSHEET_VIEWS.length) % SPREADSHEET_VIEWS.length;
  propView.value = SPREADSHEET_VIEWS[next].name;
}

// Switching threads returns spreadsheet inspector to chat
watch(activeId, () => {
  propView.value = null;
});

// Smooth scroll on new messages
watch(
  () => chat.value.messages.length,
  async () => {
    if (!active.value) return;
    await nextTick();
    if (scrollRef.value) {
      scrollRef.value.scrollTo({ top: scrollRef.value.scrollHeight, behavior: "smooth" });
    }
  },
);

// Measure floating composer height via ResizeObserver
let composerRO: ResizeObserver | null = null;

function bindComposerObserver() {
  composerRO?.disconnect();
  composerRO = null;
  const el = composerRef.value;
  if (!el) return;
  const measure = () => {
    composerH.value = el.offsetHeight;
  };
  measure();
  composerRO = new ResizeObserver(measure);
  composerRO.observe(el);
}

// Pin-to-bottom auto-scroll while streaming / artifact reveal
let threadRO: ResizeObserver | null = null;
let threadMO: MutationObserver | null = null;
let threadScrollCleanup: (() => void) | null = null;

function bindThreadPinObserver() {
  threadScrollCleanup?.();
  threadScrollCleanup = null;
  threadRO?.disconnect();
  threadRO = null;
  threadMO?.disconnect();
  threadMO = null;

  if (!active.value) return;
  const el = scrollRef.value;
  const content = el?.firstElementChild;
  if (!el || !content) return;

  let stick = true;
  let raf = 0;

  const onScroll = () => {
    stick = el.scrollHeight - el.scrollTop - el.clientHeight < 120;
  };

  const pin = () => {
    if (!stick) return;
    cancelAnimationFrame(raf);
    raf = requestAnimationFrame(() => {
      el.scrollTop = el.scrollHeight;
    });
  };

  el.addEventListener("scroll", onScroll, { passive: true });
  threadRO = new ResizeObserver(pin);
  threadRO.observe(content);
  threadMO = new MutationObserver(pin);
  threadMO.observe(content, {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: ["style"],
  });

  threadScrollCleanup = () => {
    el.removeEventListener("scroll", onScroll);
    cancelAnimationFrame(raf);
  };
}

watch(
  [active, activeId, workspaceScenario, propView],
  async () => {
    await nextTick();
    bindComposerObserver();
    bindThreadPinObserver();
  },
  { immediate: true },
);

onUnmounted(() => {
  composerRO?.disconnect();
  threadRO?.disconnect();
  threadMO?.disconnect();
  threadScrollCleanup?.();
});
</script>

<template>
  <main class="aui-shell">
    <!-- Collapsible SidebarNav -->
    <SidebarNav
      class="aui-desktop-sidebar"
      :recents="RECENTS"
      :active-title="chat.title"
      :appearance="appearance"
      footer-label="Fork this"
      @pick="pickRecent"
      @new-chat="newChat"
      @footer-click="useOpen = true"
      @update:appearance="setAppearance"
    />

    <div class="aui-workspace-col">
      <div class="aui-panels-row">
        <!-- ══ SPREADSHEET WORKSPACE MODE ══ -->
        <template v-if="workspaceScenario">
          <section class="aui-main-pane">
            <!-- Tab Bar -->
            <div class="aui-tabbar">
              <div
                v-for="c in chats"
                :key="c.id"
                class="aui-tab"
                :class="{ active: c.id === activeId }"
              >
                <button
                  type="button"
                  :aria-pressed="c.id === activeId"
                  :title="c.title ?? 'New chat'"
                  class="aui-tab-btn"
                  @click="activeId = c.id"
                >
                  <span class="aui-tab-title">{{ c.title ?? "New chat" }}</span>
                </button>
                <button
                  type="button"
                  aria-label="Close tab"
                  class="aui-tab-close"
                  @click="closeChat(c.id)"
                >
                  <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" aria-hidden="true">
                    <path d="M18 6L6 18M6 6l12 12" />
                  </svg>
                </button>
              </div>
              <button type="button" aria-label="New chat" class="aui-tab-add" @click="newChat">
                <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                  <path d="M12 5v14M5 12h14" />
                </svg>
              </button>
            </div>

            <!-- Live full-height spreadsheet -->
            <div class="aui-sheet-body">
              <RecordsTable fill />
            </div>

            <!-- Bottom spreadsheet views bar -->
            <div class="aui-views-bar">
              <button type="button" class="aui-view-btn">
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                  <path d="M4 6h16M7 12h10M10 18h4" />
                </svg>
                <span>Sort &amp; filter</span>
              </button>

              <span class="aui-views-sep" />

              <button
                v-for="v in SPREADSHEET_VIEWS"
                :key="v.name"
                type="button"
                :aria-pressed="propView === v.name"
                class="aui-view-btn"
                :class="{ active: propView === v.name }"
                @click="propView = propView === v.name ? null : v.name"
              >
                <svg
                  width="13"
                  height="13"
                  viewBox="0 0 24 24"
                  fill="none"
                  :stroke="v.color"
                  stroke-width="1.9"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                  class="shrink-0"
                  aria-hidden="true"
                >
                  <rect x="3.5" y="3.5" width="17" height="17" rx="3" />
                  <path d="M3.5 9.5h17M9.5 9.5v11" />
                </svg>
                <span>{{ v.name }}</span>
                <span class="aui-view-count tabular-nums">{{ v.count }}</span>
              </button>

              <button
                type="button"
                class="aui-view-btn is-muted"
                @click="propView = 'Custom'"
              >
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                  <path d="M12 5v14M5 12h14" />
                </svg>
                <span>New view</span>
              </button>
            </div>
          </section>

          <!-- Right 400px inspector: Chat OR PropertyConfig -->
          <aside class="aui-inspector-pane">
            <PropertyConfig
              v-if="propView"
              :view="propView"
              @close="propView = null"
              @step-view="stepSpreadsheetView"
            />
            <template v-else>
              <div class="aui-pane-header">
                <span class="aui-pane-title">Chat</span>
              </div>

              <div class="aui-thread-shell">
                <div ref="scrollRef" class="aui-thread-scroll">
                  <div
                    class="aui-thread-list is-narrow"
                    :style="{ paddingBottom: `${composerH + 16}px` }"
                  >
                    <div v-for="m in chat.messages" :key="m.id" class="aui-msg-wrap is-full">
                      <div v-if="m.role === 'user'" class="aui-user-row is-narrow">
                        <div class="aui-user-bubble">{{ m.text }}</div>
                      </div>
                      <AssistantResponse
                        v-else
                        :key="`${m.id}-${replay[chat.id] ?? 0}`"
                        :scenario-id="m.scenarioId"
                        @follow-up="handleFollowUp"
                      />
                    </div>
                  </div>
                </div>

                <div
                  class="aui-thread-fade"
                  :style="{ height: `${composerH + 32}px` }"
                />

                <div ref="composerRef" class="aui-composer-dock is-narrow">
                  <PromptBar
                    tall
                    placeholder="Reply"
                    @send="(text) => send(text, matchScenario(text))"
                  />
                </div>
              </div>
            </template>
          </aside>
        </template>

        <!-- ══ STANDARD CHAT + OPTIONAL ARTIFACT PANE ══ -->
        <template v-else>
          <section class="aui-main-pane">
            <!-- Tab Bar -->
            <div class="aui-tabbar">
              <div
                v-for="c in chats"
                :key="c.id"
                class="aui-tab"
                :class="{ active: c.id === activeId }"
              >
                <button
                  type="button"
                  :aria-pressed="c.id === activeId"
                  :title="c.title ?? 'New chat'"
                  class="aui-tab-btn"
                  @click="activeId = c.id"
                >
                  <span class="aui-tab-title">{{ c.title ?? "New chat" }}</span>
                </button>
                <button
                  type="button"
                  aria-label="Close tab"
                  class="aui-tab-close"
                  @click="closeChat(c.id)"
                >
                  <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" aria-hidden="true">
                    <path d="M18 6L6 18M6 6l12 12" />
                  </svg>
                </button>
              </div>
              <button type="button" aria-label="New chat" class="aui-tab-add" @click="newChat">
                <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                  <path d="M12 5v14M5 12h14" />
                </svg>
              </button>
            </div>

            <!-- Active Thread -->
            <div v-if="active" class="aui-thread-shell">
              <div ref="scrollRef" class="aui-thread-scroll">
                <div
                  class="aui-thread-list"
                  :style="{ paddingBottom: `${composerH + 16}px` }"
                >
                  <div
                    v-for="m in chat.messages"
                    :key="m.id"
                    class="aui-msg-wrap"
                    :class="{
                      'is-full': m.role === 'assistant' && SCENARIOS[m.scenarioId].fullBleed,
                    }"
                  >
                    <div v-if="m.role === 'user'" class="aui-user-row">
                      <div class="aui-user-bubble">{{ m.text }}</div>
                    </div>
                    <AssistantResponse
                      v-else
                      :key="`${m.id}-${replay[chat.id] ?? 0}`"
                      :scenario-id="m.scenarioId"
                      @follow-up="handleFollowUp"
                    />
                  </div>
                </div>
              </div>

              <div
                class="aui-thread-fade"
                :style="{ height: `${composerH + 32}px` }"
              />

              <div ref="composerRef" class="aui-composer-dock">
                <div class="aui-composer-measure">
                  <PromptBar
                    tall
                    placeholder="Reply"
                    @send="(text) => send(text, matchScenario(text))"
                  />
                </div>
              </div>
            </div>

            <!-- Empty State (Home Entrance Storyboard) -->
            <div v-else class="aui-empty-scroll">
              <EmptyState
                :key="chat.id"
                :offset="offset"
                @send="send"
                @shuffle="shuffleSuggestions"
              />
            </div>
          </section>

          <!-- Right Artifact Pane (360px) -->
          <aside
            v-if="active && paneMsg && paneScenario?.hasPane"
            :key="`${paneMsg.id}-${replay[chat.id] ?? 0}`"
            class="aui-artifact-pane"
          >
            <div class="aui-pane-header is-between">
              <span class="aui-pane-title">{{ paneScenario.paneTitle }}</span>
              <div class="aui-pane-actions">
                <button type="button" aria-label="Previous" class="aui-pane-ico-btn">
                  <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M15 6l-6 6 6 6" />
                  </svg>
                </button>
                <button type="button" aria-label="Next" class="aui-pane-ico-btn">
                  <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M9 6l6 6-6 6" />
                  </svg>
                </button>
                <button type="button" aria-label="Pane options" class="aui-pane-ico-btn">
                  <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                    <circle cx="5" cy="12" r="1.6" />
                    <circle cx="12" cy="12" r="1.6" />
                    <circle cx="19" cy="12" r="1.6" />
                  </svg>
                </button>
                <button
                  type="button"
                  aria-label="Close pane"
                  class="aui-pane-ico-btn"
                  @click="closedPaneId = paneMsg.id"
                >
                  <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true">
                    <path d="M18 6L6 18M6 6l12 12" />
                  </svg>
                </button>
              </div>
            </div>

            <div class="aui-pane-scroll">
              <PaneBody :beat="paneScenario.beat">
                <BrowserPane v-if="paneMsg.scenarioId === 'appeal'" />
                <template v-else-if="paneMsg.scenarioId === 'todos'">
                  <TaskRows variant="List" />
                  <div class="aui-pane-stack-gap">
                    <ContextCards />
                  </div>
                </template>
                <ContextCards v-else-if="paneMsg.scenarioId === 'find-ticket'" />
              </PaneBody>
            </div>
          </aside>
        </template>
      </div>
    </div>

    <UseThisModal :open="useOpen" @close="useOpen = false" />
  </main>
</template>

<style scoped>
.aui-shell {
  display: flex;
  height: 100dvh;
  gap: 0;
  background: var(--aui-canvas);
  padding: 10px 10px 10px 0;
  color: var(--aui-ink);
  overflow: hidden;
}

.aui-workspace-col {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  gap: 10px;
}

.aui-panels-row {
  display: flex;
  min-height: 0;
  flex: 1;
  gap: 10px;
}

.aui-main-pane {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  overflow: hidden;
  border-radius: var(--aui-radius-window);
  border: 1px solid var(--aui-line);
  background: var(--aui-page);
}

/* Multi-Tab Bar */
.aui-tabbar {
  display: flex;
  height: 44px;
  flex-shrink: 0;
  align-items: center;
  gap: 4px;
  overflow-x: auto;
  border-bottom: 1px solid var(--aui-line);
  padding: 0 8px;
  scrollbar-width: none;
}

.aui-tabbar::-webkit-scrollbar {
  display: none;
}

.aui-tab {
  display: flex;
  height: 28px;
  width: 144px;
  flex-shrink: 0;
  align-items: center;
  gap: 2px;
  border-radius: 7px;
  padding: 0 2px 0 10px;
  font-size: 12.5px;
  font-weight: 500;
  color: var(--aui-ink-2);
  transition: background-color 100ms ease, color 100ms ease;
}

.aui-tab:hover {
  background: var(--aui-hover);
  color: var(--aui-ink);
}

.aui-tab.active {
  background: var(--aui-hover-strong);
  color: var(--aui-ink);
}

.aui-tab-btn {
  min-width: 0;
  flex: 1;
  text-align: left;
}

.aui-tab-title {
  display: block;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.aui-tab-close {
  margin: -4px 0;
  display: flex;
  width: 24px;
  height: 24px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: 5px;
  color: var(--aui-ink-3);
  transition: background-color 100ms ease, color 100ms ease;
}

.aui-tab-close:hover {
  background: var(--aui-hover-strong);
  color: var(--aui-ink);
}

.aui-tab-add {
  margin-left: 2px;
  display: flex;
  width: 28px;
  height: 28px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: 7px;
  color: var(--aui-ink-3);
  transition: background-color 100ms ease, color 100ms ease;
}

.aui-tab-add:hover {
  background: var(--aui-hover);
  color: var(--aui-ink);
}

/* Thread + floating composer */
.aui-thread-shell {
  position: relative;
  display: flex;
  min-height: 0;
  flex: 1;
  flex-direction: column;
}

.aui-thread-scroll {
  min-height: 0;
  flex: 1;
  overflow-y: auto;
  overscroll-behavior: contain;
}

.aui-thread-list {
  display: flex;
  flex-direction: column;
  gap: 32px;
  padding: 32px 48px 0;
}

.aui-thread-list.is-narrow {
  padding: 32px 16px 0;
}

.aui-msg-wrap {
  margin: 0 auto;
  width: 100%;
  max-width: 720px;
}

.aui-msg-wrap.is-full {
  max-width: none;
}

.aui-user-row {
  display: flex;
  justify-content: flex-end;
  padding-left: 96px;
  animation: aui-fade-up 300ms var(--aui-ease-out-strong) both;
}

.aui-user-row.is-narrow {
  padding-left: 32px;
}

.aui-user-bubble {
  border-radius: 12px;
  background: var(--aui-field);
  padding: 8px 14px;
  font-size: 13px;
  line-height: 1.6;
  color: var(--aui-ink);
  box-shadow: var(--aui-shadow-hairline);
}

.aui-thread-fade {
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
  padding: 0 48px 24px;
}

.aui-composer-dock.is-narrow {
  padding: 12px;
}

.aui-composer-measure {
  margin: 0 auto;
  max-width: 720px;
}

.aui-empty-scroll {
  min-height: 0;
  flex: 1;
  overflow-y: auto;
}

/* Right panes */
.aui-artifact-pane {
  display: flex;
  width: 360px;
  flex-shrink: 0;
  flex-direction: column;
  overflow: hidden;
  border-radius: var(--aui-radius-window);
  border: 1px solid var(--aui-line);
  background: var(--aui-page);
  animation: aui-fade-in 300ms ease both;
}

.aui-inspector-pane {
  display: flex;
  width: 400px;
  flex-shrink: 0;
  flex-direction: column;
  overflow: hidden;
  border-radius: var(--aui-radius-window);
  border: 1px solid var(--aui-line);
  background: var(--aui-page);
  animation: aui-fade-up 400ms var(--aui-ease-out-strong) both;
}

.aui-pane-header {
  display: flex;
  height: 44px;
  flex-shrink: 0;
  align-items: center;
  border-bottom: 1px solid var(--aui-line);
  padding: 0 16px;
}

.aui-pane-header.is-between {
  justify-content: space-between;
  padding: 0 12px 0 16px;
}

.aui-pane-title {
  font-size: 13px;
  font-weight: 600;
  color: var(--aui-ink);
}

.aui-pane-actions {
  display: flex;
  align-items: center;
  gap: 2px;
  color: var(--aui-ink-3);
}

.aui-pane-ico-btn {
  display: flex;
  width: 24px;
  height: 24px;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-chip);
  transition: background-color 100ms ease, color 100ms ease;
}

.aui-pane-ico-btn:hover {
  background: var(--aui-hover);
  color: var(--aui-ink);
}

.aui-pane-scroll {
  min-height: 0;
  flex: 1;
  overflow-y: auto;
  padding: 16px;
}

.aui-pane-stack-gap {
  margin-top: 24px;
}

/* Spreadsheet workspace body & bottom views bar */
.aui-sheet-body {
  display: flex;
  min-height: 0;
  flex: 1;
  flex-direction: column;
}

.aui-views-bar {
  display: flex;
  height: 40px;
  flex-shrink: 0;
  align-items: center;
  gap: 4px;
  overflow-x: auto;
  border-top: 1px solid var(--aui-line);
  padding: 0 8px;
}

.aui-view-btn {
  display: inline-flex;
  height: 28px;
  flex-shrink: 0;
  align-items: center;
  gap: 6px;
  border-radius: 7px;
  padding: 0 10px;
  font-size: 12.5px;
  font-weight: 500;
  color: var(--aui-ink-2);
  transition: background-color 100ms ease, color 100ms ease;
}

.aui-view-btn:hover {
  background: var(--aui-hover);
  color: var(--aui-ink);
}

.aui-view-btn.active {
  background: var(--aui-hover-strong);
  color: var(--aui-ink);
}

.aui-view-btn.is-muted {
  margin-left: 2px;
  padding: 0 8px;
  color: var(--aui-ink-3);
}

.aui-view-btn.is-muted:hover {
  color: var(--aui-ink);
}

.aui-views-sep {
  margin: 0 4px;
  height: 16px;
  width: 1px;
  flex-shrink: 0;
  background: var(--aui-line);
}

.aui-view-count {
  font-size: 11px;
  color: var(--aui-ink-3);
}

.shrink-0 {
  flex-shrink: 0;
}

@media (max-width: 1024px) {
  .aui-shell {
    padding: 10px;
  }
  .aui-desktop-sidebar,
  .aui-artifact-pane,
  .aui-inspector-pane {
    display: none;
  }
  .aui-thread-list {
    padding: 24px 16px 0;
  }
  .aui-composer-dock {
    padding: 0 16px 16px;
  }
  .aui-user-row {
    padding-left: 40px;
  }
}
</style>
