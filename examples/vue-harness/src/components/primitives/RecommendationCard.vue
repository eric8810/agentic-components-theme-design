<script setup lang="ts">
import { computed, ref } from "vue";
import AuiButton, { type ButtonVariant } from "../atoms/AuiButton.vue";
import AuiEntityChip from "../atoms/AuiEntityChip.vue";
import AuiValuePill from "../atoms/AuiValuePill.vue";

type RecOption = {
  key: "high" | "review" | "none";
  short: string;
  signal: number;
  tone: string;
  label: string;
  cta: string;
  ctaVariant: ButtonVariant;
};

const OPTIONS: RecOption[] = [
  {
    key: "high",
    short: "Reorder from Cone King · 7-day lead",
    signal: 3,
    tone: "var(--aui-success)",
    label: "High confidence",
    cta: "Accept",
    ctaVariant: "accent",
  },
  {
    key: "review",
    short: "Switch to Vanilla Madagascar",
    signal: 2,
    tone: "var(--aui-warning)",
    label: "Needs review",
    cta: "Configure",
    ctaVariant: "primary",
  },
  {
    key: "none",
    short: "Full restock across every SKU",
    signal: 0,
    tone: "var(--aui-ink-3)",
    label: "No signal",
    cta: "Accept full restock",
    ctaVariant: "primary",
  },
];

const selected = ref(0);
const open = ref(false);
const accepted = ref(false);

const active = computed(() => OPTIONS[selected.value]);
const others = computed(() =>
  OPTIONS.map((o, i) => ({ o, i })).filter(({ i }) => i !== selected.value),
);

function promote(index: number) {
  selected.value = index;
  accepted.value = false;
}
</script>

<template>
  <div class="aui-card aui-rec-card">
    <div class="aui-card-pad">
      <span class="aui-rec-title">Want me to place this restock order?</span>
      <p :key="active.key" class="aui-rec-body">
        <template v-if="active.key === 'high'">
          Reorder waffle cones from
          <AuiEntityChip name="Cone King" />
          with lead time <AuiValuePill tone="green">7 days</AuiValuePill>
        </template>
        <template v-else-if="active.key === 'review'">
          Switch vanilla to <AuiValuePill>Vanilla Madagascar</AuiValuePill> for peak season.
        </template>
        <template v-else>
          Fall back to a <span class="aui-rec-strong">full restock</span> across every SKU.
        </template>
      </p>
    </div>

    <!-- Alternatives drawer -->
    <div class="aui-rec-drawer" :class="{ open }">
      <div class="aui-rec-drawer-clip">
        <div class="aui-rec-drawer-inner">
          <p class="aui-rec-drawer-label">Other options</p>
          <button
            v-for="{ o, i } in others"
            :key="o.key"
            type="button"
            class="aui-rec-alt-row"
            @click="promote(i)"
          >
            <span class="aui-meter">
              <span
                v-for="bar in 3"
                :key="bar"
                class="aui-meter-bar"
                :style="{ background: bar - 1 < o.signal ? o.tone : 'var(--aui-line-strong)' }"
              />
            </span>
            <span class="aui-rec-alt-short">{{ o.short }}</span>
            <span class="aui-rec-alt-label">{{ o.label }}</span>
          </button>
        </div>
      </div>
    </div>

    <div class="aui-card-footer aui-rec-footer">
      <span class="aui-rec-signal">
        <span class="aui-meter">
          <span
            v-for="bar in 3"
            :key="bar"
            class="aui-meter-bar"
            :style="{ background: bar - 1 < active.signal ? active.tone : 'var(--aui-line-strong)' }"
          />
        </span>
        <span class="aui-rec-signal-text">{{ active.label }}</span>
      </span>

      <span class="aui-rec-actions">
        <AuiButton
          variant="secondary"
          size="sm"
          :aria-expanded="open"
          @click="open = !open"
        >
          Alternatives
        </AuiButton>
        <AuiButton
          :variant="accepted ? 'success' : active.ctaVariant"
          size="sm"
          @click="accepted = true"
        >
          {{ accepted ? "Accepted" : active.cta }}
        </AuiButton>
      </span>
    </div>
  </div>
</template>

<style scoped>
.aui-rec-card {
  width: 100%;
  max-width: 380px;
}

.aui-rec-title {
  display: block;
  font-size: 14px;
  font-weight: 500;
  color: var(--aui-ink);
}

.aui-rec-body {
  margin-top: 6px;
  min-height: 48px;
  font-size: 13px;
  line-height: 1.6;
  color: var(--aui-ink-2);
  animation: aui-fade-in 180ms ease-out both;
}

.aui-rec-strong {
  font-weight: 500;
  color: var(--aui-ink);
}

.aui-rec-drawer {
  display: grid;
  grid-template-rows: 0fr;
  opacity: 0;
  transition:
    grid-template-rows 300ms var(--aui-ease-link),
    opacity 300ms var(--aui-ease-link);
}

.aui-rec-drawer.open {
  grid-template-rows: 1fr;
  opacity: 1;
}

.aui-rec-drawer-clip {
  overflow: hidden;
}

.aui-rec-drawer-inner {
  border-top: 1px solid var(--aui-line);
  background: var(--aui-surface);
  padding: 8px;
}

.aui-rec-drawer-label {
  padding: 0 6px 4px;
  font-size: 11px;
  font-weight: 500;
  color: var(--aui-ink-3);
}

.aui-rec-alt-row {
  display: flex;
  width: 100%;
  align-items: center;
  gap: 10px;
  border-radius: var(--aui-radius-control);
  padding: 6px;
  text-align: left;
  transition: background-color 100ms ease;
}

.aui-rec-alt-row:hover {
  background: var(--aui-hover);
}

.aui-rec-alt-short {
  min-width: 0;
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 12.5px;
  color: var(--aui-ink);
}

.aui-rec-alt-label {
  flex-shrink: 0;
  font-size: 11px;
  color: var(--aui-ink-3);
}

.aui-meter {
  display: inline-flex;
  align-items: flex-end;
  gap: 2px;
}

.aui-meter-bar {
  width: 4px;
  height: 10px;
  border-radius: 9999px;
  transition: background-color 300ms ease;
}

.aui-rec-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  background: var(--aui-surface);
}

.aui-rec-signal {
  display: inline-flex;
  align-items: center;
  gap: 8px;
}

.aui-rec-signal-text {
  font-size: 12.5px;
  font-weight: 500;
  color: var(--aui-ink-2);
}

.aui-rec-actions {
  margin-right: -2px;
  display: inline-flex;
  align-items: center;
  gap: 8px;
}
</style>
