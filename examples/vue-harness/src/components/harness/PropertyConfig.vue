<script setup lang="ts">
import { ref } from "vue";
import AuiSwitch from "../atoms/AuiSwitch.vue";

defineProps<{
  view: string;
}>();

const emit = defineEmits<{
  close: [];
  stepView: [dir: -1 | 1];
}>();

const grounding = ref(false);
const recomputing = ref(false);

function triggerRecompute() {
  recomputing.value = true;
  setTimeout(() => {
    recomputing.value = false;
  }, 900);
}
</script>

<template>
  <div class="aui-prop-root">
    <div class="aui-prop-head">
      <span class="aui-prop-head-title">Property configuration</span>
      <div class="aui-prop-head-btns">
        <button
          type="button"
          aria-label="Previous view"
          class="aui-prop-ico-btn"
          @click="emit('stepView', -1)"
        >
          <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M15 6l-6 6 6 6" />
          </svg>
        </button>
        <button
          type="button"
          aria-label="Next view"
          class="aui-prop-ico-btn"
          @click="emit('stepView', 1)"
        >
          <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M9 6l6 6-6 6" />
          </svg>
        </button>
        <button
          type="button"
          aria-label="Back to chat"
          class="aui-prop-ico-btn"
          @click="emit('close')"
        >
          <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true">
            <path d="M18 6L6 18M6 6l12 12" />
          </svg>
        </button>
      </div>
    </div>

    <div class="aui-prop-body">
      <div class="aui-prop-view-title">{{ view }} suppliers</div>

      <div class="aui-prop-rows">
        <div class="aui-prop-row">
          <span class="aui-prop-label">Type</span>
          <span class="aui-prop-val">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="M4 6h16M4 12h10M4 18h7" />
            </svg>
            View filter
          </span>
        </div>

        <div class="aui-prop-row">
          <span class="aui-prop-label">Model</span>
          <span class="aui-prop-val">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="var(--aui-accent)" aria-hidden="true">
              <path d="M12 3l1.7 5.1a2 2 0 0 0 1.2 1.2L20 11l-5.1 1.7a2 2 0 0 0-1.2 1.2L12 19l-1.7-5.1a2 2 0 0 0-1.2-1.2L4 11l5.1-1.7a2 2 0 0 0 1.2-1.2z" />
            </svg>
            Sprinkles 5
          </span>
        </div>

        <div class="aui-prop-row">
          <span class="aui-prop-label">Grounding</span>
          <AuiSwitch v-model="grounding" label="Grounding" />
        </div>
      </div>

      <div class="aui-prop-rule-box">
        Only surface <span class="aui-prop-chip">{{ view }}</span> suppliers with a strong, recent connection — nothing else.
      </div>

      <button type="button" class="aui-prop-recompute-btn" @click="triggerRecompute">
        <svg
          width="14"
          height="14"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="1.9"
          stroke-linecap="round"
          stroke-linejoin="round"
          :class="{ spinning: recomputing }"
          aria-hidden="true"
        >
          <path d="M21 12a9 9 0 1 1-2.64-6.36M21 3v6h-6" />
        </svg>
        <span>{{ recomputing ? "Recomputing…" : "Recompute stale fields" }}</span>
      </button>

      <div class="aui-prop-links">
        <button type="button" class="aui-prop-link-row">
          <span class="aui-prop-bolt">
            <svg width="15" height="15" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
              <path d="M13 2 4.5 13H11l-1 9 8.5-11H12l1-9Z" />
            </svg>
          </span>
          <span>Use webhooks to integrate with other tools</span>
        </button>

        <button type="button" class="aui-prop-link-row">
          <span class="aui-prop-bolt">
            <svg width="15" height="15" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
              <path d="M13 2 4.5 13H11l-1 9 8.5-11H12l1-9Z" />
            </svg>
          </span>
          <span>Configure a Zapier integration</span>
        </button>
      </div>

      <button type="button" class="aui-prop-delete-btn" @click="emit('close')">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <path d="M4 7h16M9 7V5a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2M6 7l1 13a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1l1-13" />
        </svg>
        <span>Delete property</span>
      </button>
    </div>
  </div>
</template>

<style scoped>
.aui-prop-root {
  display: flex;
  min-height: 0;
  flex: 1;
  flex-direction: column;
  animation: aui-fade-in 160ms ease-out both;
}

.aui-prop-head {
  display: flex;
  height: 44px;
  flex-shrink: 0;
  align-items: center;
  justify-content: space-between;
  border-bottom: 1px solid var(--aui-line);
  padding: 0 12px 0 16px;
}

.aui-prop-head-title {
  font-size: 13px;
  font-weight: 600;
  color: var(--aui-ink);
}

.aui-prop-head-btns {
  display: flex;
  align-items: center;
  gap: 2px;
  color: var(--aui-ink-3);
}

.aui-prop-ico-btn {
  display: flex;
  width: 24px;
  height: 24px;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-chip);
  transition: background-color 100ms ease, color 100ms ease;
}

.aui-prop-ico-btn:hover {
  background: var(--aui-hover);
  color: var(--aui-ink);
}

.aui-prop-body {
  min-height: 0;
  flex: 1;
  overflow-y: auto;
  padding: 16px;
}

.aui-prop-view-title {
  font-size: 14px;
  font-weight: 600;
  color: var(--aui-ink);
}

.aui-prop-rows {
  margin-top: 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.aui-prop-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.aui-prop-label {
  font-size: 13px;
  color: var(--aui-ink-3);
}

.aui-prop-val {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 13px;
  font-weight: 500;
  color: var(--aui-ink);
}

.aui-prop-rule-box {
  margin-top: 16px;
  border-radius: var(--aui-radius-card);
  background: var(--aui-inset);
  padding: 12px;
  font-size: 13px;
  line-height: 1.6;
  color: var(--aui-ink-2);
  box-shadow: var(--aui-shadow-hairline);
}

.aui-prop-chip {
  border-radius: 5px;
  background: var(--aui-accent-tint);
  padding: 2px 6px;
  font-size: 12px;
  font-weight: 500;
  color: var(--aui-accent-ink);
}

.aui-prop-recompute-btn {
  margin-top: 12px;
  display: flex;
  height: 36px;
  width: 100%;
  align-items: center;
  justify-content: center;
  gap: 8px;
  border-radius: 9px;
  font-size: 12.5px;
  font-weight: 500;
  color: var(--aui-ink);
  box-shadow: var(--aui-shadow-btn);
  transition: background-color 150ms ease, transform 150ms ease;
}

.aui-prop-recompute-btn:hover {
  background: var(--aui-hover);
}

.aui-prop-recompute-btn:active {
  transform: scale(0.98);
}

.spinning {
  animation: aui-spin 700ms linear infinite;
}

.aui-prop-links {
  margin-top: 24px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.aui-prop-link-row {
  margin: 0 -6px;
  display: flex;
  align-items: center;
  gap: 10px;
  border-radius: var(--aui-radius-control);
  padding: 8px 6px;
  text-align: left;
  font-size: 13px;
  color: var(--aui-ink);
  transition: background-color 100ms ease;
}

.aui-prop-link-row:hover {
  background: var(--aui-hover);
}

.aui-prop-bolt {
  display: inline-flex;
  color: var(--aui-accent);
}

.aui-prop-delete-btn {
  margin-top: 16px;
  display: flex;
  height: 36px;
  width: 100%;
  align-items: center;
  justify-content: center;
  gap: 8px;
  border-radius: 9px;
  background: var(--aui-danger-tint);
  font-size: 12.5px;
  font-weight: 500;
  color: var(--aui-danger);
  transition: filter 150ms ease, transform 150ms ease;
}

.aui-prop-delete-btn:hover {
  filter: brightness(0.95);
}

.aui-prop-delete-btn:active {
  transform: scale(0.98);
}
</style>
