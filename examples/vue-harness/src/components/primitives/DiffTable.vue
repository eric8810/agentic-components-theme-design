<script lang="ts">
export type DiffRow = {
  key: string;
  id: string;
  dept: "Classic" | "Retro" | "Seasonal";
  email: string;
  removed: boolean;
};

const DEFAULT_ROWS: DiffRow[] = [
  { key: "rocky", id: "Rocky Road", dept: "Classic", email: "aurora-scoops", removed: true },
  { key: "bubblegum", id: "Bubblegum", dept: "Retro", email: "kumo-creamery", removed: true },
  { key: "mint", id: "Mint Chip", dept: "Classic", email: "maple-orbit", removed: false },
];
</script>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import AuiButton from "../atoms/AuiButton.vue";

const STAGE_DELAYS = [180, 260];

withDefaults(
  defineProps<{
    rows?: DiffRow[];
  }>(),
  {
    rows: () => DEFAULT_ROWS,
  },
);

const stage = ref(0);
const accepted = ref(false);
const edits = ref<Record<string, boolean>>({
  rocky: true,
  bubblegum: true,
  pistachio: true,
});
let timer: ReturnType<typeof setTimeout> | null = null;

function advanceStage() {
  if (stage.value >= STAGE_DELAYS.length) return;
  timer = setTimeout(() => {
    stage.value += 1;
    advanceStage();
  }, STAGE_DELAYS[stage.value]);
}

onMounted(() => {
  advanceStage();
});

onUnmounted(() => {
  if (timer) clearTimeout(timer);
});

const tinted = computed(() => stage.value >= 1);
const settled = computed(() => stage.value >= 2);
const removals = computed(() => ["rocky", "bubblegum"].filter((k) => edits.value[k]).length);
const additions = computed(() => (edits.value.pistachio ? 1 : 0));
const totalChanges = computed(() => removals.value + additions.value);

function toggleEdit(key: string) {
  if (accepted.value) return;
  edits.value = { ...edits.value, [key]: !edits.value[key] };
}
</script>

<template>
  <div class="aui-diff-wrap">
    <div class="aui-card aui-diff-card">
      <div class="aui-card-bar aui-diff-bar">
        <span class="aui-diff-title">Proposed menu cleanup</span>
        <span v-if="settled && !accepted" class="aui-diff-hint">Click changed rows to toggle</span>
      </div>

      <table class="aui-diff-table">
        <colgroup>
          <col style="width: 34%" />
          <col style="width: 30%" />
          <col style="width: 36%" />
        </colgroup>
        <thead>
          <tr class="aui-diff-head-row">
            <th class="aui-diff-th">Flavor</th>
            <th class="aui-diff-th">Category</th>
            <th class="aui-diff-th">Supplier</th>
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="row in rows"
            :key="row.key"
            :tabindex="row.removed && settled && !accepted ? 0 : undefined"
            :aria-selected="row.removed ? edits[row.key] : undefined"
            class="aui-diff-row"
            :class="{
              'is-removed': row.removed && tinted && edits[row.key],
              'is-interactive': row.removed && settled && !accepted,
            }"
            @click="row.removed && settled && !accepted && toggleEdit(row.key)"
            @keydown.enter.prevent="row.removed && settled && !accepted && toggleEdit(row.key)"
            @keydown.space.prevent="row.removed && settled && !accepted && toggleEdit(row.key)"
          >
            <td
              class="aui-diff-td aui-diff-flavor tabular-nums"
              :class="{ 'is-red': row.removed && tinted && edits[row.key] }"
            >
              {{ row.id }}
            </td>
            <td class="aui-diff-td">
              <span
                class="aui-diff-cat"
                :class="{ 'is-dim': row.removed && tinted && edits[row.key] }"
              >
                <span class="aui-diff-dot" :class="`dept-${row.dept.toLowerCase()}`" />
                <span class="aui-diff-cat-label">{{ row.dept }}</span>
              </span>
            </td>
            <td
              class="aui-diff-td aui-diff-supplier"
              :class="{ 'is-struck': row.removed && tinted && edits[row.key] }"
            >
              <span class="aui-diff-cell-flex">
                <span class="aui-diff-ellipsis">{{ row.email }}</span>
                <span
                  v-if="row.removed && settled"
                  aria-hidden="true"
                  class="aui-inc-mark"
                  :class="edits[row.key] ? 'is-red' : 'is-off'"
                >
                  <svg v-if="edits[row.key]" width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M20 6L9 17l-5-5" />
                  </svg>
                </span>
              </span>
            </td>
          </tr>

          <!-- Added row (animated reveal) -->
          <tr>
            <td colspan="3" class="aui-diff-added-td">
              <div class="aui-diff-added-collapse" :class="{ open: settled }">
                <div class="aui-diff-added-clip">
                  <div
                    role="checkbox"
                    :tabindex="accepted ? -1 : 0"
                    :aria-checked="edits.pistachio"
                    aria-label="Include adding Pistachio"
                    class="aui-diff-added-grid"
                    :class="{
                      'is-included': edits.pistachio,
                      'is-interactive': !accepted,
                    }"
                    @click="!accepted && toggleEdit('pistachio')"
                    @keydown.enter.prevent="!accepted && toggleEdit('pistachio')"
                    @keydown.space.prevent="!accepted && toggleEdit('pistachio')"
                  >
                    <span
                      class="aui-diff-td aui-diff-flavor tabular-nums"
                      :class="edits.pistachio ? 'is-green' : 'is-muted'"
                    >
                      Pistachio
                    </span>
                    <span class="aui-diff-td">
                      <span class="aui-diff-cat is-surface">
                        <span class="aui-diff-dot dept-green" />
                        <span class="aui-diff-cat-label">Seasonal</span>
                      </span>
                    </span>
                    <span
                      class="aui-diff-td aui-diff-supplier"
                      :class="edits.pistachio ? 'is-green' : 'is-muted'"
                    >
                      <span class="aui-diff-cell-flex">
                        <span class="aui-diff-ellipsis">maple-orbit</span>
                        <span
                          aria-hidden="true"
                          class="aui-inc-mark"
                          :class="edits.pistachio ? 'is-green' : 'is-off'"
                        >
                          <svg v-if="edits.pistachio" width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
                            <path d="M20 6L9 17l-5-5" />
                          </svg>
                        </span>
                      </span>
                    </span>
                  </div>
                </div>
              </div>
            </td>
          </tr>
        </tbody>
      </table>

      <!-- Footer -->
      <div v-if="settled" class="aui-card-footer aui-diff-footer">
        <span v-if="accepted" class="aui-diff-applied">
          <span class="aui-diff-applied-icon">
            <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
              <path d="M20 6L9 17l-5-5" />
            </svg>
          </span>
          {{ totalChanges }} {{ totalChanges === 1 ? "edit" : "edits" }} applied
        </span>

        <template v-else>
          <span class="aui-diff-summary tabular-nums">
            {{ removals }} {{ removals === 1 ? "removal" : "removals" }} · {{ additions }}
            {{ additions === 1 ? "addition" : "additions" }}
          </span>
          <AuiButton
            variant="accent"
            size="sm"
            :disabled="totalChanges === 0"
            @click="accepted = true"
          >
            Apply {{ totalChanges }} {{ totalChanges === 1 ? "change" : "changes" }}
          </AuiButton>
        </template>
      </div>
    </div>
  </div>
</template>

<style scoped>
.aui-diff-wrap {
  width: 100%;
  max-width: 380px;
}

.aui-diff-card {
  position: relative;
}

.aui-diff-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.aui-diff-title {
  font-size: 12.5px;
  font-weight: 500;
  color: var(--aui-ink);
}

.aui-diff-hint {
  font-size: 11px;
  color: var(--aui-ink-3);
}

.aui-diff-table {
  width: 100%;
  table-layout: fixed;
  border-collapse: collapse;
  text-align: left;
}

.aui-diff-head-row {
  border-bottom: 1px solid var(--aui-line);
}

.aui-diff-th {
  padding: 10px 12px;
  font-size: 12px;
  font-weight: 500;
  color: var(--aui-ink-3);
}

.aui-diff-row {
  border-bottom: 1px solid var(--aui-line);
  transition: background-color 150ms ease, filter 150ms ease;
}

.aui-diff-row.is-removed {
  background: var(--aui-danger-tint);
}

.aui-diff-row.is-interactive {
  cursor: pointer;
}

.aui-diff-row.is-interactive:hover {
  filter: brightness(0.985);
}

.aui-diff-td {
  padding: 10px 12px;
  transition: color 200ms ease;
}

.aui-diff-flavor {
  font-size: 13px;
  font-weight: 500;
  color: var(--aui-ink);
}

.aui-diff-flavor.is-red {
  color: var(--aui-danger);
}

.aui-diff-flavor.is-green {
  color: var(--aui-success);
}

.aui-diff-flavor.is-muted {
  color: var(--aui-ink-3);
}

.aui-diff-cat {
  display: inline-flex;
  height: 22px;
  align-items: center;
  gap: 6px;
  border-radius: var(--aui-radius-pill);
  background: var(--aui-inset);
  padding: 0 8px;
  font-size: 11.5px;
  font-weight: 500;
  box-shadow: var(--aui-shadow-hairline);
  transition: opacity 200ms ease;
}

.aui-diff-cat.is-surface {
  background: var(--aui-surface);
}

.aui-diff-cat.is-dim {
  opacity: 0.55;
}

.aui-diff-cat-label {
  color: var(--aui-ink-2);
}

.aui-diff-dot {
  width: 6px;
  height: 6px;
  border-radius: 9999px;
}

.dept-classic {
  background: var(--aui-accent);
}

.dept-retro {
  background: var(--aui-ink-3);
}

.dept-seasonal {
  background: var(--aui-warning);
}

.dept-green {
  background: var(--aui-success);
}

.aui-diff-supplier {
  font-size: 12.5px;
  white-space: nowrap;
  color: var(--aui-ink-2);
}

.aui-diff-supplier.is-struck {
  color: var(--aui-danger);
  text-decoration: line-through;
  text-decoration-color: color-mix(in srgb, var(--aui-danger) 50%, transparent);
}

.aui-diff-supplier.is-green {
  color: var(--aui-success);
}

.aui-diff-supplier.is-muted {
  color: var(--aui-ink-3);
}

.aui-diff-cell-flex {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.aui-diff-ellipsis {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.aui-inc-mark {
  display: inline-flex;
  width: 18px;
  height: 18px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: 5px;
  transition: background-color 150ms ease, color 150ms ease, transform 150ms ease;
}

.aui-inc-mark.is-red {
  background: var(--aui-danger);
  color: #ffffff;
  transform: scale(1);
}

.aui-inc-mark.is-green {
  background: var(--aui-success);
  color: #ffffff;
  transform: scale(1);
}

.aui-inc-mark.is-off {
  background: var(--aui-inset);
  color: var(--aui-ink-3);
  box-shadow: var(--aui-shadow-hairline);
  transform: scale(0.92);
}

.aui-diff-added-td {
  padding: 0;
}

.aui-diff-added-collapse {
  display: grid;
  grid-template-rows: 0fr;
  opacity: 0;
  transition:
    grid-template-rows 200ms var(--aui-ease-out-strong),
    opacity 200ms var(--aui-ease-out-strong);
}

.aui-diff-added-collapse.open {
  grid-template-rows: 1fr;
  opacity: 1;
}

.aui-diff-added-clip {
  overflow: hidden;
}

.aui-diff-added-grid {
  display: grid;
  grid-template-columns: 34% 30% 36%;
  align-items: center;
  border-top: 1px solid var(--aui-line);
  transition: background-color 150ms ease, filter 150ms ease;
}

.aui-diff-added-grid.is-included {
  background: var(--aui-success-tint);
}

.aui-diff-added-grid.is-interactive {
  cursor: pointer;
}

.aui-diff-added-grid.is-interactive:hover {
  filter: brightness(0.985);
}

.aui-diff-footer {
  display: flex;
  min-height: 44px;
  align-items: center;
  justify-content: space-between;
  border-top: 1px solid var(--aui-line);
  animation: aui-fade-up 180ms var(--aui-ease-out-strong) both;
}

.aui-diff-summary {
  font-size: 11.5px;
  color: var(--aui-ink-3);
}

.aui-diff-applied {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  border-radius: var(--aui-radius-pill);
  background: var(--aui-success-tint);
  padding: 4px 10px 4px 4px;
  font-size: 12.5px;
  font-weight: 500;
  color: var(--aui-success);
  animation: aui-pop-in 180ms var(--aui-ease-out-strong) both;
}

.aui-diff-applied-icon {
  display: inline-flex;
  width: 18px;
  height: 18px;
  align-items: center;
  justify-content: center;
  border-radius: 9999px;
  background: var(--aui-success);
  color: #ffffff;
}
</style>
