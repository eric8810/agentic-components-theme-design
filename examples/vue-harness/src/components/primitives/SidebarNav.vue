<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import type { Appearance } from "../../composables/useTheme";
import type { ScenarioId, SidebarRecent } from "../../data/scenarios";
import AuiGlideMenu from "../atoms/AuiGlideMenu.vue";
import AuiThemeToggle from "../atoms/AuiThemeToggle.vue";

const WORKSPACE = { key: "creamery", name: "Creamery Ops", monogram: "C" };

const props = withDefaults(
  defineProps<{
    recents: SidebarRecent[];
    activeTitle: string | null;
    appearance: Appearance;
    footerLabel?: string;
  }>(),
  {
    footerLabel: "Fork this",
  },
);

const emit = defineEmits<{
  pick: [id: ScenarioId, label: string, prompt?: string];
  newChat: [];
  footerClick: [];
  "update:appearance": [value: Appearance];
}>();

const collapsed = ref(false);
const activeNav = ref<"chats" | "home" | "invite">("chats");
const workspaceOpen = ref(false);
const workspacePos = ref({ top: 0, left: 0 });
const searchOpen = ref(false);
const query = ref("");

const workspaceBtnRef = ref<HTMLButtonElement | null>(null);
const searchInputRef = ref<HTMLInputElement | null>(null);
const primaryGlideRef = ref<InstanceType<typeof AuiGlideMenu> | null>(null);
const recentsGlideRef = ref<InstanceType<typeof AuiGlideMenu> | null>(null);

const visibleRecents = computed(() => {
  const q = query.value.trim().toLowerCase();
  if (!q) return props.recents;
  return props.recents.filter((item) => item.label.toLowerCase().includes(q));
});

watch(searchOpen, async (open) => {
  if (open) {
    await nextTick();
    searchInputRef.value?.focus();
  }
});

function toggleWorkspaceMenu() {
  if (!workspaceOpen.value && workspaceBtnRef.value) {
    const rect = workspaceBtnRef.value.getBoundingClientRect();
    workspacePos.value = { top: rect.bottom + 6, left: rect.left };
  }
  workspaceOpen.value = !workspaceOpen.value;
}

function collapseSidebar() {
  collapsed.value = true;
  workspaceOpen.value = false;
  searchOpen.value = false;
  query.value = "";
  primaryGlideRef.value?.hide();
  recentsGlideRef.value?.hide();
}

function expandSidebar() {
  collapsed.value = false;
  primaryGlideRef.value?.hide();
}

function closeSearch() {
  searchOpen.value = false;
  query.value = "";
}

function onDocPointerDown(event: PointerEvent) {
  if (!workspaceOpen.value) return;
  const target = event.target as Element | null;
  if (!target?.closest("[data-workspace-trigger]") && !target?.closest("[data-workspace-menu]")) {
    workspaceOpen.value = false;
  }
}

onMounted(() => {
  document.addEventListener("pointerdown", onDocPointerDown);
});

onUnmounted(() => {
  document.removeEventListener("pointerdown", onDocPointerDown);
});
</script>

<template>
  <aside
    :data-sidebar-collapsed="collapsed ? 'true' : 'false'"
    aria-label="Workspace navigation"
    class="aui-sidebar"
    :style="{ width: `${collapsed ? 52 : 224}px` }"
  >
    <div class="aui-sidebar-inner">
      <!-- Top workspace switcher + collapse/expand control -->
      <div class="aui-sidebar-top">
        <button
          ref="workspaceBtnRef"
          data-workspace-trigger
          type="button"
          :aria-expanded="workspaceOpen"
          :aria-hidden="collapsed"
          :tabindex="collapsed ? -1 : 0"
          class="sidebar-workspace-control"
          @click="toggleWorkspaceMenu"
        >
          <span class="sidebar-logo">
            <!-- Popsicle / ice cream brand mark -->
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="M8 10a4 4 0 0 1 8 0v5a2 2 0 0 1-2 2h-4a2 2 0 0 1-2-2v-5z" />
              <path d="M12 17v4" />
              <path d="M10.5 9.5v3M13.5 9.5v3" />
            </svg>
          </span>
          <span class="sidebar-copy aui-ws-name">{{ WORKSPACE.name }}</span>
          <span class="sidebar-copy aui-ws-chev">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="M6 9l6 6 6-6" />
            </svg>
          </span>
        </button>

        <button
          type="button"
          aria-label="Collapse sidebar"
          :aria-hidden="collapsed"
          :tabindex="collapsed ? -1 : 0"
          class="sidebar-collapse-control"
          @click="collapseSidebar"
        >
          <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <rect x="3" y="4" width="18" height="16" rx="2.5" />
            <path d="M9 4v16" />
            <path d="M15 9l-3 3 3 3" />
          </svg>
        </button>

        <button
          type="button"
          aria-label="Expand sidebar"
          :aria-hidden="!collapsed"
          :tabindex="collapsed ? 0 : -1"
          class="sidebar-expand-control"
          @click="expandSidebar"
        >
          <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <rect x="3" y="4" width="18" height="16" rx="2.5" />
            <path d="M9 4v16" />
            <path d="M13 9l3 3-3 3" />
          </svg>
        </button>
      </div>

      <!-- Primary rail -->
      <AuiGlideMenu
        ref="primaryGlideRef"
        row-selector="[data-row]"
        radius="nav"
        strong
        gap="1px"
        class="aui-sidebar-glide"
      >
        <button
          data-row
          type="button"
          class="sidebar-row"
          title="New chat"
          @click="activeNav = 'chats'; emit('newChat')"
        >
          <span class="aui-rail-icon">
            <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="M12 20h9" />
              <path d="M16.5 3.5a2.12 2.12 0 1 1 3 3L7 19l-4 1 1-4Z" />
            </svg>
          </span>
          <span class="sidebar-copy aui-rail-label">New chat</span>
        </button>

        <button
          data-row
          type="button"
          class="sidebar-row"
          :class="{ 'is-active': activeNav === 'home' }"
          title="Home"
          @click="activeNav = 'home'; emit('newChat')"
        >
          <span class="aui-rail-icon" :class="{ active: activeNav === 'home' }">
            <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="M3 10.5 12 3l9 7.5" />
              <path d="M5 9.5V20a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V9.5" />
            </svg>
          </span>
          <span class="sidebar-copy aui-rail-label" :class="{ active: activeNav === 'home' }">Home</span>
        </button>

        <button
          data-row
          type="button"
          class="sidebar-row"
          :class="{ 'is-active': activeNav === 'invite' }"
          title="Invite users"
          @click="activeNav = 'invite'"
        >
          <span class="aui-rail-icon" :class="{ active: activeNav === 'invite' }">
            <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2" />
              <circle cx="9" cy="7" r="4" />
              <path d="M19 8v6M16 11h6" />
            </svg>
          </span>
          <span class="sidebar-copy aui-rail-label" :class="{ active: activeNav === 'invite' }">
            Invite users
          </span>
          <span class="sidebar-copy aui-rail-count tabular-nums">3/10</span>
        </button>
      </AuiGlideMenu>

      <!-- Searchable Chats history -->
      <div class="aui-sidebar-history">
        <div class="sidebar-copy aui-chats-header">
          <div class="aui-chats-title" :class="{ hidden: searchOpen }" :aria-hidden="searchOpen">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="M6 9l6 6 6-6" />
            </svg>
            <span>Chats</span>
          </div>

          <button
            type="button"
            aria-label="Search chats"
            :aria-expanded="searchOpen"
            class="aui-search-trigger"
            :class="{ hidden: searchOpen }"
            @click="searchOpen = true"
          >
            <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
              <circle cx="11" cy="11" r="7" />
              <path d="M21 21l-4.3-4.3" />
            </svg>
          </button>

          <div
            class="aui-search-box"
            :class="{ open: searchOpen }"
            :style="{ width: searchOpen ? '100%' : '28px' }"
          >
            <span class="aui-search-box-ico">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                <circle cx="11" cy="11" r="7" />
                <path d="M21 21l-4.3-4.3" />
              </svg>
            </span>
            <input
              ref="searchInputRef"
              v-model="query"
              placeholder="Search chats"
              aria-label="Search chat history"
              class="aui-search-input"
              @keydown.escape="closeSearch"
            />
            <button
              type="button"
              aria-label="Close chat search"
              class="aui-search-close"
              @click="closeSearch"
            >
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true">
                <path d="M18 6L6 18M6 6l12 12" />
              </svg>
            </button>
          </div>
        </div>

        <AuiGlideMenu
          ref="recentsGlideRef"
          row-selector="[data-row]"
          radius="nav"
          strong
          gap="1px"
          class="aui-sidebar-glide"
        >
          <button
            v-for="item in visibleRecents"
            :key="item.id"
            data-row
            type="button"
            :title="item.label"
            class="sidebar-row aui-recent-row"
            :class="{ 'is-active': item.label === activeTitle }"
            @click="activeNav = 'chats'; emit('pick', item.id, item.label, item.prompt)"
          >
            <span class="sidebar-copy aui-recent-label" :class="{ active: item.label === activeTitle }">
              {{ item.label }}
            </span>
          </button>

          <div v-if="query && visibleRecents.length === 0" class="sidebar-copy aui-no-chats">
            No chats found
          </div>
        </AuiGlideMenu>
      </div>

      <!-- Footer: Fork this + Theme toggle (compact single icon when collapsed!) -->
      <div class="aui-sidebar-footer">
        <div v-if="collapsed" class="aui-footer-collapsed">
          <AuiThemeToggle
            :model-value="appearance"
            compact
            @update:model-value="emit('update:appearance', $event)"
          />
        </div>
        <div v-else class="aui-footer-expanded sidebar-copy">
          <button
            type="button"
            class="aui-fork-btn"
            @click="emit('footerClick')"
          >
            {{ footerLabel }}
          </button>
          <AuiThemeToggle
            :model-value="appearance"
            @update:model-value="emit('update:appearance', $event)"
          />
        </div>
      </div>
    </div>

    <!-- Portaled Workspace Menu -->
    <Teleport to="body">
      <div
        v-if="workspaceOpen"
        data-workspace-menu
        class="aui-ws-menu"
        :style="{ top: `${workspacePos.top}px`, left: `${workspacePos.left}px` }"
      >
        <AuiGlideMenu radius="control" strong gap="1px">
          <button
            data-menu-row
            type="button"
            class="aui-ws-menu-row is-header"
            @click="workspaceOpen = false"
          >
            <span class="aui-ws-monogram">{{ WORKSPACE.monogram }}</span>
            <span class="aui-ws-menu-title">{{ WORKSPACE.name }}</span>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" class="shrink-0" aria-hidden="true">
              <path d="M20 6L9 17l-5-5" />
            </svg>
          </button>

          <div class="aui-ws-divider" />

          <button data-menu-row type="button" class="aui-ws-menu-row" @click="workspaceOpen = false">
            <span class="aui-ws-row-ico">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                <path d="M12 5v14M5 12h14" />
              </svg>
            </span>
            <span class="aui-ws-row-label">New workspace</span>
          </button>

          <button data-menu-row type="button" class="aui-ws-menu-row" @click="workspaceOpen = false">
            <span class="aui-ws-row-ico">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <circle cx="12" cy="12" r="3" />
                <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33h.08a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51h.08a1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82v.08a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
              </svg>
            </span>
            <span class="aui-ws-row-label">Workspace settings</span>
          </button>

          <button data-menu-row type="button" class="aui-ws-menu-row" @click="workspaceOpen = false">
            <span class="aui-ws-row-ico">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2" />
                <circle cx="9" cy="7" r="4" />
                <path d="M19 8v6M16 11h6" />
              </svg>
            </span>
            <span class="aui-ws-row-label">Invite team members</span>
          </button>

          <div class="aui-ws-divider" />

          <button data-menu-row type="button" class="aui-ws-menu-row" @click="workspaceOpen = false">
            <span class="aui-ws-row-ico">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4" />
                <polyline points="16 17 21 12 16 7" />
                <line x1="21" y1="12" x2="9" y2="12" />
              </svg>
            </span>
            <span class="aui-ws-row-label">Sign out</span>
          </button>
        </AuiGlideMenu>
      </div>
    </Teleport>
  </aside>
</template>

<style scoped>
.aui-sidebar {
  position: relative;
  display: flex;
  height: 100%;
  flex-shrink: 0;
  overflow: hidden;
  transition: width 280ms var(--aui-ease-link);
}

.aui-sidebar-inner {
  display: flex;
  min-height: 0;
  width: 224px;
  flex-shrink: 0;
  flex-direction: column;
}

.aui-sidebar-top {
  position: relative;
  margin-bottom: 10px;
  height: 40px;
  flex-shrink: 0;
}

.sidebar-workspace-control {
  position: absolute;
  left: 8px;
  top: 4px;
  display: flex;
  height: 32px;
  width: 164px;
  align-items: center;
  border-radius: var(--aui-radius-control);
  padding: 0 8px;
  text-align: left;
  transition: background-color 100ms ease, transform 120ms ease;
}

.sidebar-workspace-control:hover {
  background: var(--aui-hover-strong);
}

.sidebar-workspace-control:active {
  transform: scale(0.99);
}

.sidebar-logo {
  display: flex;
  width: 20px;
  height: 20px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  color: var(--aui-ink);
  transition: opacity 180ms ease-out;
}

.aui-ws-name {
  margin-left: 6px;
  min-width: 0;
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 14px;
  font-weight: 500;
  color: var(--aui-ink-2);
}

.aui-ws-chev {
  margin-left: 4px;
  display: flex;
  flex-shrink: 0;
  color: var(--aui-ink-3);
}

.sidebar-collapse-control {
  position: absolute;
  right: 8px;
  top: 4px;
  display: flex;
  width: 32px;
  height: 32px;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-control);
  color: var(--aui-ink-3);
  transition: opacity 180ms ease-out, background-color 150ms ease, color 150ms ease;
}

.sidebar-collapse-control:hover {
  background: var(--aui-hover-strong);
  color: var(--aui-ink);
}

.sidebar-expand-control {
  position: absolute;
  left: 8px;
  top: 2px;
  display: flex;
  width: 36px;
  height: 36px;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-control);
  color: var(--aui-ink-3);
  pointer-events: none;
  opacity: 0;
  transition: opacity 180ms ease-out, background-color 150ms ease, color 150ms ease;
}

.sidebar-expand-control:hover {
  background: var(--aui-hover-strong);
  color: var(--aui-ink);
}

/* Primary & recent nav rows */
.sidebar-row {
  position: relative;
  z-index: 10;
  margin: 0 8px;
  display: flex;
  height: 32px;
  width: 208px;
  align-items: center;
  border-radius: var(--aui-radius-control);
  padding: 0 8px;
  text-align: left;
  transition:
    width 180ms var(--aui-ease-link),
    background-color 150ms ease,
    color 150ms ease,
    transform 150ms ease;
}

.sidebar-row:active {
  transform: scale(0.98);
}

.sidebar-row.is-active {
  background: var(--aui-hover-strong);
}

/* Suppress static active bg while gliding to prevent double highlight */
.aui-sidebar-glide.is-gliding .sidebar-row.is-active {
  background: transparent;
}

.aui-rail-icon {
  display: flex;
  width: 20px;
  height: 20px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  color: var(--aui-ink-2);
}

.aui-rail-icon.active {
  color: var(--aui-ink);
}

.sidebar-copy {
  opacity: 1;
  transform: translateX(0);
  transition:
    opacity 180ms ease-out,
    transform 180ms var(--aui-ease-link);
}

.aui-rail-label {
  margin-left: 6px;
  min-width: 0;
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 14px;
  font-weight: 500;
  color: var(--aui-ink-2);
}

.aui-rail-label.active {
  color: var(--aui-ink);
}

.aui-rail-count {
  margin-right: 4px;
  flex-shrink: 0;
  font-size: 12px;
  font-weight: 500;
  color: var(--aui-ink-3);
}

/* Collapsed state overrides — icons locked at x=26, labels cleanly hidden */
[data-sidebar-collapsed="true"] .sidebar-row {
  width: 36px;
}

[data-sidebar-collapsed="true"] .sidebar-copy {
  pointer-events: none;
  opacity: 0;
  transform: translateX(-8px);
}

[data-sidebar-collapsed="true"] .sidebar-workspace-control {
  pointer-events: none;
}

[data-sidebar-collapsed="true"] .sidebar-logo,
[data-sidebar-collapsed="true"] .sidebar-collapse-control {
  pointer-events: none;
  opacity: 0;
}

[data-sidebar-collapsed="true"] .sidebar-expand-control {
  pointer-events: auto;
  opacity: 1;
}

[data-sidebar-collapsed="true"] .aui-recent-row {
  pointer-events: none;
}

[data-sidebar-collapsed="true"] :deep(.aui-glide-pill) {
  width: 36px !important;
}

/* History section */
.aui-sidebar-history {
  margin-top: 12px;
  min-height: 0;
  flex: 1;
  overflow-y: auto;
}

.aui-chats-header {
  position: relative;
  margin: 0 8px 4px;
  height: 32px;
}

.aui-chats-title {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 0 8px;
  font-size: 12.5px;
  font-weight: 500;
  color: var(--aui-ink-3);
  transition: opacity 180ms var(--aui-ease-link), transform 180ms var(--aui-ease-link);
}

.aui-chats-title.hidden {
  pointer-events: none;
  opacity: 0;
  transform: translateX(-4px);
}

.aui-search-trigger {
  position: absolute;
  right: 0;
  top: 0;
  z-index: 10;
  display: flex;
  width: 32px;
  height: 32px;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-control);
  color: var(--aui-ink-3);
  transition: opacity 180ms ease, background-color 120ms ease, color 120ms ease, transform 120ms ease;
}

.aui-search-trigger:hover {
  background: var(--aui-hover-strong);
  color: var(--aui-ink);
}

.aui-search-trigger:active {
  transform: scale(0.96);
}

.aui-search-trigger.hidden {
  pointer-events: none;
  opacity: 0;
}

.aui-search-box {
  position: absolute;
  right: 0;
  top: 0;
  z-index: 20;
  display: flex;
  height: 32px;
  align-items: center;
  overflow: hidden;
  border-radius: var(--aui-radius-control);
  background: var(--aui-field);
  color: var(--aui-ink-3);
  box-shadow: var(--aui-shadow-hairline);
  pointer-events: none;
  opacity: 0;
  transition: width 180ms var(--aui-ease-link), opacity 180ms var(--aui-ease-link);
}

.aui-search-box.open {
  pointer-events: auto;
  opacity: 1;
}

.aui-search-box:focus-within {
  color: var(--aui-ink-2);
}

.aui-search-box-ico {
  margin-left: 8px;
  display: flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
}

.aui-search-input {
  margin-left: 6px;
  min-width: 0;
  flex: 1;
  border: 0;
  background: transparent;
  font-size: 13px;
  font-weight: 500;
  color: var(--aui-ink);
}

.aui-search-input::placeholder {
  color: var(--aui-ink-3);
}

.aui-search-close {
  display: flex;
  width: 32px;
  height: 32px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-control);
  color: var(--aui-ink-3);
  transition: background-color 150ms ease, color 150ms ease, transform 120ms ease;
}

.aui-search-close:hover {
  background: var(--aui-hover-strong);
  color: var(--aui-ink);
}

.aui-search-close:active {
  transform: scale(0.96);
}

.aui-recent-label {
  min-width: 0;
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 14px;
  font-weight: 500;
  color: var(--aui-ink-2);
}

.aui-recent-label.active {
  color: var(--aui-ink);
}

.aui-no-chats {
  margin: 0 8px;
  padding: 8px;
  font-size: 12.5px;
  color: var(--aui-ink-3);
}

/* Footer */
.aui-sidebar-footer {
  margin-top: 12px;
  border-top: 1px solid var(--aui-line);
  padding: 12px 8px 0;
}

.aui-footer-collapsed {
  display: flex;
  width: 36px;
  justify-content: center;
}

.aui-footer-expanded {
  display: flex;
  width: 208px;
  align-items: center;
  gap: 6px;
}

.aui-fork-btn {
  display: flex;
  height: 32px;
  min-width: 0;
  flex: 1;
  align-items: center;
  justify-content: center;
  gap: 6px;
  border-radius: var(--aui-radius-control);
  background: var(--aui-hover-strong);
  font-size: 12.5px;
  font-weight: 500;
  color: var(--aui-ink);
  transition: background-color 150ms ease, transform 150ms ease;
}

.aui-fork-btn:hover {
  background: var(--aui-line-strong);
}

.aui-fork-btn:active {
  transform: scale(0.98);
}

/* Workspace popover menu */
.aui-ws-menu {
  position: fixed;
  z-index: 50;
  width: 256px;
  border-radius: var(--aui-radius-window);
  background: var(--aui-surface);
  padding: 6px;
  box-shadow: var(--aui-shadow-overlay);
  animation: aui-pop-in 180ms var(--aui-ease-out-strong) both;
  transform-origin: top left;
}

.aui-ws-menu-row {
  position: relative;
  z-index: 10;
  display: flex;
  height: 36px;
  width: 100%;
  align-items: center;
  gap: 6px;
  border-radius: var(--aui-radius-control);
  padding: 0 8px;
  text-align: left;
  color: var(--aui-ink);
}

.aui-ws-menu-row.is-header {
  height: 40px;
}

.aui-ws-monogram {
  display: flex;
  width: 24px;
  height: 24px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: 7px;
  background: var(--aui-ink);
  font-size: 11px;
  font-weight: 600;
  color: var(--aui-surface);
}

.aui-ws-menu-title {
  min-width: 0;
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 13.5px;
  font-weight: 500;
}

.aui-ws-divider {
  margin: 4px 0;
  height: 1px;
  background: var(--aui-line);
}

.aui-ws-row-ico {
  display: flex;
  width: 20px;
  height: 20px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  color: var(--aui-ink-2);
}

.aui-ws-row-label {
  min-width: 0;
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 13.5px;
  color: var(--aui-ink);
}

.shrink-0 {
  flex-shrink: 0;
}
</style>
