<script setup lang="ts">
import { ref } from "vue";
import type { TaskItem } from "../../protocol/types";

withDefaults(
  defineProps<{
    tasks: TaskItem[];
    variant?: "Capsules" | "List";
  }>(),
  { variant: "List" },
);

const openMap = ref<Record<string, boolean>>({});
function toggle(id: string) {
  openMap.value = { ...openMap.value, [id]: !openMap.value[id] };
}
</script>

<template>
  <div class="aui-task-rows" :class="variant === 'List' ? 'is-list aui-card' : 'is-capsules'">
    <div
      v-for="task in tasks"
      :key="task.id"
      class="aui-task-item"
      :class="{ 'is-open': !!openMap[task.id], 'is-capsule': variant === 'Capsules' }"
    >
      <button
        type="button"
        class="aui-task-trigger"
        :aria-expanded="!!openMap[task.id]"
        @click="toggle(task.id)"
      >
        <span class="aui-task-badge">
          <span v-if="task.status === 'completed'" class="aui-circle-badge is-ok">
            <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
              <path d="M20 6L9 17l-5-5" />
            </svg>
          </span>
          <span v-else-if="task.status === 'failed'" class="aui-circle-badge is-err">×</span>
          <span v-else class="aui-ring-badge" :class="{ spinning: task.status === 'running' }">
            <span class="tabular-nums">{{ task.step ?? "•" }}</span>
          </span>
        </span>
        <span class="aui-task-label">{{ task.label }}</span>
        <!-- Keep row balanced in 360px side pane: show status pill for done/failed, metric for running/pending -->
        <span v-if="task.status === 'completed'" class="aui-task-pill is-ok">Completed</span>
        <span v-else-if="task.status === 'failed'" class="aui-task-pill is-err">Failed</span>
        <span v-else class="aui-task-metric tabular-nums">{{ task.metric }}</span>
        <span class="aui-task-chevron" :class="{ open: !!openMap[task.id] }" aria-hidden="true">
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
            <path d="M6 9l6 6 6-6" />
          </svg>
        </span>
      </button>

      <div class="aui-task-collapse" :class="{ open: !!openMap[task.id] }">
        <div class="aui-task-clip">
          <div class="aui-task-details">
            <span aria-hidden="true" class="aui-task-rail" />
            <div class="aui-task-detail-list">
              <div v-for="d in task.details" :key="d.label" class="aui-task-detail-row">
                <span class="aui-detail-label">{{ d.label }}</span>
                <span class="font-mono tabular-nums aui-detail-meta">{{ d.meta }}</span>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.aui-task-rows.is-capsules {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.aui-task-item {
  transition: border-radius 280ms var(--aui-ease-out-strong), background-color 150ms ease;
}
.aui-task-item:hover {
  background: var(--aui-inset);
}
.is-list .aui-task-item {
  border-bottom: 1px solid var(--aui-line);
}
.is-list .aui-task-item:last-child {
  border-bottom: 0;
}
.aui-task-item.is-capsule {
  background: var(--aui-surface);
  box-shadow: var(--aui-shadow-card);
  border-radius: 22px;
  overflow: hidden;
}
.aui-task-item.is-capsule.is-open {
  border-radius: var(--aui-radius-window);
}
.aui-task-trigger {
  display: flex;
  width: 100%;
  height: 44px;
  align-items: center;
  gap: 10px;
  padding: 0 10px;
  text-align: left;
}
.aui-task-badge {
  display: inline-flex;
  width: 24px;
  height: 24px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
}
.aui-circle-badge {
  display: inline-flex;
  width: 22px;
  height: 22px;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-pill);
  color: #fff;
  font-size: 12px;
  font-weight: 600;
}
.aui-circle-badge.is-ok { background: var(--aui-success); }
.aui-circle-badge.is-err { background: var(--aui-danger); }
.aui-ring-badge {
  position: relative;
  display: inline-flex;
  width: 24px;
  height: 24px;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-pill);
  border: 2px solid var(--aui-line);
  font-size: 10.5px;
  font-weight: 600;
  color: var(--aui-ink);
}
.aui-ring-badge.spinning::before {
  content: "";
  position: absolute;
  inset: -2px;
  border-radius: var(--aui-radius-pill);
  border: 2px solid transparent;
  border-top-color: var(--aui-ink-3);
  animation: aui-spin 1.1s linear infinite;
}
.aui-task-label {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 13px;
  font-weight: 500;
  color: var(--aui-ink);
}
.aui-task-metric {
  flex-shrink: 0;
  font-size: 12px;
  color: var(--aui-ink-2);
}
.aui-task-pill {
  display: inline-flex;
  height: 22px;
  flex-shrink: 0;
  align-items: center;
  border-radius: var(--aui-radius-pill);
  padding: 0 8px;
  font-size: 11.5px;
  font-weight: 500;
  animation: aui-fade-in 200ms ease-out both;
}
.aui-task-pill.is-ok {
  background: var(--aui-success-tint);
  color: var(--aui-success);
}
.aui-task-pill.is-err {
  background: var(--aui-danger-tint);
  color: var(--aui-danger);
}
.aui-task-chevron {
  display: inline-flex;
  width: 20px;
  height: 20px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  margin-left: -4px;
  color: var(--aui-ink-3);
  transition: transform 280ms var(--aui-ease-out-strong);
}
.aui-task-chevron.open {
  transform: rotate(180deg);
}
.aui-task-collapse {
  display: grid;
  grid-template-rows: 0fr;
  opacity: 0;
  transition: grid-template-rows 280ms var(--aui-ease-out-strong), opacity 240ms ease;
}
.aui-task-collapse.open {
  grid-template-rows: 1fr;
  opacity: 1;
}
.aui-task-clip {
  overflow: hidden;
}
.aui-task-details {
  display: grid;
  grid-template-columns: 24px 1fr;
  gap: 10px;
  padding: 0 12px 10px 10px;
}
.aui-task-rail {
  width: 1px;
  margin: 0 auto;
  background: var(--aui-line);
}
.aui-task-detail-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.aui-task-detail-row {
  display: flex;
  justify-content: space-between;
  gap: 8px;
}
.aui-detail-label { font-size: 12px; color: var(--aui-ink-2); }
.aui-detail-meta { font-size: 11.5px; color: var(--aui-ink-3); }
</style>
