<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import {
  INITIAL_SUPPLIER_ROWS,
  STRENGTH_META,
  competitorsFor,
  type RecordRow,
} from "../../data/suppliers";
import AuiGlideMenu from "../atoms/AuiGlideMenu.vue";
import AuiSwitch from "../atoms/AuiSwitch.vue";
import RecordsTagList from "./RecordsTagList.vue";

type SortKey = "name" | "last" | "strength";
type ColumnKey = "company" | "categories" | "last" | "strength" | "links" | "ai";
type ToolKind = "model" | "web" | "user";
type PromptTemplate = { before: string; chip?: string; after?: string };
type ColumnMeta = {
  type: string;
  tool: string;
  toolKind: ToolKind;
  inputs?: string;
  prompt?: PromptTemplate;
};

const AI_LABEL = "Competitors";

const DEFAULT_COLUMN_WIDTHS: Record<ColumnKey, number> = {
  company: 270,
  categories: 275,
  last: 190,
  strength: 210,
  links: 175,
  ai: 240,
};

const COLUMN_META: Record<string, ColumnMeta> = {
  Company: { type: "Text", tool: "User input", toolKind: "user" },
  Categories: {
    type: "Multi select",
    tool: "Sprinkles 5",
    toolKind: "model",
    inputs: "Company",
    prompt: { before: "Tag each ", chip: "Company", after: " with its market categories." },
  },
  "Last interaction": { type: "Date", tool: "User input", toolKind: "user" },
  "Connection strength": {
    type: "Single select",
    tool: "Sprinkles 5",
    toolKind: "model",
    inputs: "Last interaction",
    prompt: { before: "Score the relationship from ", chip: "Last interaction", after: "." },
  },
  Links: {
    type: "URL",
    tool: "Web search",
    toolKind: "web",
    inputs: "Company",
    prompt: { before: "Find the website for ", chip: "Company", after: "." },
  },
  [AI_LABEL]: {
    type: "Text",
    tool: "Web search",
    toolKind: "web",
    inputs: "Company",
    prompt: { before: "Find competitors for ", chip: "Company" },
  },
};

const NEW_PROPERTY_TYPES = [
  "Text",
  "File",
  "Collection",
  "Single select",
  "Multi select",
  "URL",
  "Reference",
  "JSON",
  "File splitter",
];
const MODEL_OPTIONS = ["Sprinkles 5", "Sprinkles 4.2", "Sprinkles Mini"];
const INPUT_OPTIONS = [
  "Company",
  "Categories",
  "Last interaction",
  "Connection strength",
  "Links",
];

const props = withDefaults(
  defineProps<{
    rows?: RecordRow[];
    fill?: boolean;
  }>(),
  {
    rows: () => INITIAL_SUPPLIER_ROWS,
    fill: false,
  },
);

const tableRef = ref<HTMLTableElement | null>(null);
const scrollRef = ref<HTMLElement | null>(null);
const aiThRef = ref<HTMLTableCellElement | null>(null);

const selected = ref<Set<string>>(new Set());
const sort = ref<{ key: SortKey; dir: 1 | -1 }>({ key: "name", dir: 1 });
const columnWidths = ref<Record<ColumnKey, number>>({ ...DEFAULT_COLUMN_WIDTHS });
const actionColumnWidth = ref(100);
const columnWidthsLocked = ref(false);
const resizingColumn = ref<ColumnKey | null>(null);
let initialColumnWidths: Record<ColumnKey, number> | null = null;

// Popovers
const prop = ref<{ col: string; x: number; y: number; flipSub?: boolean } | null>(null);
const grounding = ref(false);
const groundingHelpOpen = ref(false);
const configMenu = ref<"type" | "tool" | "inputs" | null>(null);
const columnOverrides = ref<Record<string, Partial<ColumnMeta>>>({});
const inputSelections = ref<Record<string, string[]>>({});
const pinnedColumns = ref<Set<string>>(new Set());
const moreSettingsOpen = ref(false);
const advancedSettings = ref({ required: false, allowEmpty: true, confidence: false });

const addOpen = ref<{ x: number; y: number } | null>(null);
const tableMenuOpen = ref<{ x: number; y: number } | null>(null);

// AI column lifecycle
const aiAdded = ref(false);
const aiDone = ref(false);
const calc = ref<{ col: string; resolved: number } | null>(null);
let calcTimer: ReturnType<typeof setTimeout> | null = null;
let ignoreScroll = false;

const visibleRows = computed(() => {
  return [...props.rows].sort((a, b) => {
    const val =
      sort.value.key === "name"
        ? a.name.localeCompare(b.name)
        : sort.value.key === "last"
          ? a.last.localeCompare(b.last)
          : STRENGTH_META[a.strength].rank - STRENGTH_META[b.strength].rank;
    return val * sort.value.dir;
  });
});

const allSelected = computed(
  () => visibleRows.value.length > 0 && visibleRows.value.every((r) => selected.value.has(r.id)),
);
const partiallySelected = computed(
  () => !allSelected.value && visibleRows.value.some((r) => selected.value.has(r.id)),
);

const activeMeta = computed<ColumnMeta | null>(() => {
  if (!prop.value) return null;
  return { ...COLUMN_META[prop.value.col], ...columnOverrides.value[prop.value.col] };
});

const selectedInputs = computed<string[]>(() => {
  if (!prop.value || !activeMeta.value) return [];
  return (
    inputSelections.value[prop.value.col] ??
    (activeMeta.value.inputs ? [activeMeta.value.inputs] : [])
  );
});

const tableWidth = computed(
  () =>
    columnWidths.value.company +
    columnWidths.value.categories +
    columnWidths.value.last +
    columnWidths.value.strength +
    columnWidths.value.links +
    (aiAdded.value ? columnWidths.value.ai : 0) +
    actionColumnWidth.value,
);

const averageStrengthPct = computed(() => {
  if (!props.rows.length) return 0;
  const total = props.rows.reduce((sum, r) => sum + STRENGTH_META[r.strength].rank, 0);
  return Math.round((total / props.rows.length / 3) * 100);
});

const linksCount = computed(() => props.rows.filter((r) => r.website).length);

function closeAllPopovers() {
  prop.value = null;
  configMenu.value = null;
  groundingHelpOpen.value = false;
  moreSettingsOpen.value = false;
  addOpen.value = null;
  tableMenuOpen.value = null;
}

// Stagger row-by-row resolution
watch(
  calc,
  (current) => {
    if (calcTimer) {
      clearTimeout(calcTimer);
      calcTimer = null;
    }
    if (!current) return;
    if (current.resolved > visibleRows.value.length) {
      if (current.col === AI_LABEL) aiDone.value = true;
      calc.value = null;
      return;
    }
    calcTimer = setTimeout(() => {
      if (calc.value) {
        calc.value = { ...calc.value, resolved: calc.value.resolved + 1 };
      }
    }, 110);
  },
  { immediate: true },
);

function isCalc(col: string, index: number): boolean {
  return !!calc.value && calc.value.col === col && index >= calc.value.resolved;
}

function toggleSort(key: SortKey) {
  if (sort.value.key === key) {
    sort.value = { key, dir: (sort.value.dir * -1) as 1 | -1 };
  } else {
    sort.value = { key, dir: 1 };
  }
}

function toggleRow(id: string) {
  const next = new Set(selected.value);
  if (next.has(id)) next.delete(id);
  else next.add(id);
  selected.value = next;
}

function toggleAll() {
  const next = new Set(selected.value);
  if (allSelected.value) {
    visibleRows.value.forEach((r) => next.delete(r.id));
  } else {
    visibleRows.value.forEach((r) => next.add(r.id));
  }
  selected.value = next;
}

function openProp(col: string, event: MouseEvent) {
  const th = (event.currentTarget as Element).closest("th");
  if (!th) return;
  addOpen.value = null;
  tableMenuOpen.value = null;
  configMenu.value = null;
  groundingHelpOpen.value = false;
  moreSettingsOpen.value = false;
  if (prop.value?.col === col) {
    prop.value = null;
    return;
  }
  const rect = th.getBoundingClientRect();
  const x = Math.max(8, Math.min(rect.left, window.innerWidth - 336));
  prop.value = {
    col,
    x,
    y: Math.max(12, Math.min(rect.bottom + 6, window.innerHeight - 440)),
    flipSub: x + 320 + 240 > window.innerWidth,
  };
}

function openAddMenu(event: MouseEvent) {
  prop.value = null;
  tableMenuOpen.value = null;
  const rect = (event.currentTarget as Element).getBoundingClientRect();
  addOpen.value = addOpen.value
    ? null
    : { x: Math.max(8, Math.min(rect.left, window.innerWidth - 276)), y: rect.bottom + 6 };
}

function openTableMenu(event: MouseEvent) {
  prop.value = null;
  addOpen.value = null;
  const rect = (event.currentTarget as Element).getBoundingClientRect();
  tableMenuOpen.value = tableMenuOpen.value
    ? null
    : {
        x: Math.max(8, Math.min(rect.right - 220, window.innerWidth - 228)),
        y: rect.bottom + 6,
      };
}

async function addAiProperty() {
  addOpen.value = null;
  aiDone.value = false;
  aiAdded.value = true;
  await nextTick();
  if (scrollRef.value) {
    ignoreScroll = true;
    scrollRef.value.scrollLeft = scrollRef.value.scrollWidth;
  }
  await nextTick();
  if (aiThRef.value) {
    const rect = aiThRef.value.getBoundingClientRect();
    const x = Math.max(8, Math.min(rect.left, window.innerWidth - 336));
    prop.value = {
      col: AI_LABEL,
      x,
      y: Math.max(12, Math.min(rect.bottom + 6, window.innerHeight - 440)),
      flipSub: x + 320 + 240 > window.innerWidth,
    };
  }
}

function runCalculation() {
  if (!prop.value || calc.value) return;
  calc.value = { col: prop.value.col, resolved: 0 };
  prop.value = null;
}

function selectPropType(type: string) {
  if (!prop.value) return;
  columnOverrides.value = {
    ...columnOverrides.value,
    [prop.value.col]: { ...columnOverrides.value[prop.value.col], type },
  };
  configMenu.value = null;
}

function selectPropTool(tool: string) {
  if (!prop.value) return;
  columnOverrides.value = {
    ...columnOverrides.value,
    [prop.value.col]: { ...columnOverrides.value[prop.value.col], tool, toolKind: "model" },
  };
  configMenu.value = null;
}

function toggleInputSelection(input: string) {
  if (!prop.value || !activeMeta.value) return;
  const existing =
    inputSelections.value[prop.value.col] ??
    (activeMeta.value.inputs ? [activeMeta.value.inputs] : []);
  const next = existing.includes(input)
    ? existing.filter((x) => x !== input)
    : [...existing, input];
  inputSelections.value = { ...inputSelections.value, [prop.value.col]: next };
}

function togglePin() {
  if (!prop.value) return;
  const next = new Set(pinnedColumns.value);
  if (next.has(prop.value.col)) next.delete(prop.value.col);
  else next.add(prop.value.col);
  pinnedColumns.value = next;
}

function hideAiColumn() {
  aiAdded.value = false;
  aiDone.value = false;
  prop.value = null;
}

function startColumnResize(key: ColumnKey, minWidth = 120, event: PointerEvent) {
  event.preventDefault();
  event.stopPropagation();
  closeAllPopovers();

  const startX = event.clientX;
  const startWidth = columnWidths.value[key];
  const prevCursor = document.body.style.cursor;
  const prevSelect = document.body.style.userSelect;
  document.body.style.cursor = "col-resize";
  document.body.style.userSelect = "none";
  resizingColumn.value = key;

  const move = (moveEvent: PointerEvent) => {
    const w = Math.max(minWidth, startWidth + moveEvent.clientX - startX);
    columnWidths.value = { ...columnWidths.value, [key]: w };
  };
  const finish = () => {
    window.removeEventListener("pointermove", move);
    window.removeEventListener("pointerup", finish);
    window.removeEventListener("pointercancel", finish);
    document.body.style.cursor = prevCursor;
    document.body.style.userSelect = prevSelect;
    resizingColumn.value = null;
  };

  window.addEventListener("pointermove", move);
  window.addEventListener("pointerup", finish);
  window.addEventListener("pointercancel", finish);
}

function onScroll() {
  if (ignoreScroll) {
    ignoreScroll = false;
    return;
  }
  closeAllPopovers();
}

function onDocPointerDown(event: PointerEvent) {
  if (!prop.value && !addOpen.value && !tableMenuOpen.value) return;
  const target = event.target as Element | null;
  if (!target?.closest("[data-recpop]")) {
    closeAllPopovers();
  }
}

onMounted(async () => {
  document.addEventListener("pointerdown", onDocPointerDown);
  await nextTick();
  if (!columnWidthsLocked.value && tableRef.value) {
    const headers = Array.from(tableRef.value.querySelectorAll<HTMLTableCellElement>("thead th"));
    if (headers.length >= 6) {
      const measured: Record<ColumnKey, number> = {
        company: Math.max(220, headers[0].getBoundingClientRect().width),
        categories: Math.max(220, headers[1].getBoundingClientRect().width),
        last: Math.max(160, headers[2].getBoundingClientRect().width),
        strength: Math.max(180, headers[3].getBoundingClientRect().width),
        links: Math.max(160, headers[4].getBoundingClientRect().width),
        ai: DEFAULT_COLUMN_WIDTHS.ai,
      };
      initialColumnWidths = { ...measured };
      columnWidths.value = measured;
      actionColumnWidth.value = Math.max(88, headers[headers.length - 1].getBoundingClientRect().width);
      columnWidthsLocked.value = true;
    }
  }
});

onUnmounted(() => {
  document.removeEventListener("pointerdown", onDocPointerDown);
  if (calcTimer) clearTimeout(calcTimer);
});

function compactColumns() {
  columnWidths.value = {
    company: 220,
    categories: 220,
    last: 155,
    strength: 180,
    links: 160,
    ai: 200,
  };
  tableMenuOpen.value = null;
}

function resetColumns() {
  columnWidths.value = { ...(initialColumnWidths ?? DEFAULT_COLUMN_WIDTHS) };
  tableMenuOpen.value = null;
}

function clearSelection() {
  selected.value = new Set();
  tableMenuOpen.value = null;
}

function openAddFromTableMenu() {
  if (!tableMenuOpen.value) return;
  const pos = tableMenuOpen.value;
  tableMenuOpen.value = null;
  addOpen.value = { x: Math.max(8, Math.min(pos.x, window.innerWidth - 276)), y: pos.y };
}
</script>

<template>
  <div class="records-shell" :class="{ 'is-fill': fill }">
    <div
      ref="scrollRef"
      class="records-scroll"
      tabindex="0"
      aria-label="Companies table. Scroll horizontally and vertically to view all columns and records."
      @scroll="onScroll"
    >
      <table
        ref="tableRef"
        class="records-table"
        :style="{ width: columnWidthsLocked ? `${tableWidth}px` : '100%', minWidth: `${tableWidth}px` }"
      >
        <colgroup>
          <col :style="{ width: `${columnWidths.company}px` }" />
          <col :style="{ width: `${columnWidths.categories}px` }" />
          <col :style="{ width: `${columnWidths.last}px` }" />
          <col :style="{ width: `${columnWidths.strength}px` }" />
          <col :style="{ width: `${columnWidths.links}px` }" />
          <col v-if="aiAdded" :style="{ width: `${columnWidths.ai}px` }" />
          <col :style="{ width: `${actionColumnWidth}px` }" />
        </colgroup>

        <thead>
          <tr>
            <!-- Company sticky header -->
            <th
              class="records-header-cell records-sticky-cell"
              :class="{ 'is-colsel': prop?.col === 'Company' }"
            >
              <div class="records-company-header" @click="openProp('Company', $event)">
                <label class="records-checkbox" title="Select all companies" @click.stop>
                  <input
                    type="checkbox"
                    :checked="allSelected"
                    aria-label="Select all companies"
                    @change="toggleAll"
                  />
                  <span class="records-checkbox-box" :class="{ 'is-active': allSelected || partiallySelected }">
                    <span v-if="partiallySelected" class="records-checkbox-dash" />
                    <svg v-else-if="allSelected" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                      <path d="m5 12 4 4L19 6" />
                    </svg>
                  </span>
                </label>
                <span>Company</span>
              </div>
              <span
                role="separator"
                aria-orientation="vertical"
                aria-label="Resize Company column"
                class="records-resize-handle"
                :class="{ 'is-resizing': resizingColumn === 'company' }"
                @pointerdown="startColumnResize('company', 180, $event)"
              />
            </th>

            <!-- Categories header -->
            <th class="records-header-cell" :class="{ 'is-colsel': prop?.col === 'Categories' }">
              <button type="button" class="records-header-button" @click="openProp('Categories', $event)">
                <span class="records-header-icon">
                  <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M11 6h9M11 12h9M11 18h9" />
                    <path d="M4 6l1.5 1.5L8 5M4 12l1.5 1.5L8 11M4 18l1.5 1.5L8 17" />
                  </svg>
                </span>
                <span class="truncate">Categories</span>
              </button>
              <span
                role="separator"
                aria-orientation="vertical"
                aria-label="Resize Categories column"
                class="records-resize-handle"
                :class="{ 'is-resizing': resizingColumn === 'categories' }"
                @pointerdown="startColumnResize('categories', 120, $event)"
              />
            </th>

            <!-- Last interaction header -->
            <th class="records-header-cell" :class="{ 'is-colsel': prop?.col === 'Last interaction' }">
              <button type="button" class="records-header-button" @click="openProp('Last interaction', $event)">
                <span class="records-header-icon">
                  <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <rect x="3" y="5" width="18" height="16" rx="2.5" />
                    <path d="M8 3v4M16 3v4M3 10h18" />
                  </svg>
                </span>
                <span class="truncate">Last interaction</span>
                <span
                  role="button"
                  tabindex="0"
                  aria-label="Sort by Last interaction"
                  class="records-sort"
                  :class="{ 'is-visible': sort.key === 'last' }"
                  :style="{ transform: sort.key === 'last' && sort.dir === -1 ? 'rotate(180deg)' : undefined }"
                  @click.stop="toggleSort('last')"
                  @keydown.enter.prevent.stop="toggleSort('last')"
                  @keydown.space.prevent.stop="toggleSort('last')"
                >
                  <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M12 5v14M5 12l7 7 7-7" />
                  </svg>
                </span>
              </button>
              <span
                role="separator"
                aria-orientation="vertical"
                aria-label="Resize Last interaction column"
                class="records-resize-handle"
                :class="{ 'is-resizing': resizingColumn === 'last' }"
                @pointerdown="startColumnResize('last', 120, $event)"
              />
            </th>

            <!-- Connection strength header -->
            <th class="records-header-cell" :class="{ 'is-colsel': prop?.col === 'Connection strength' }">
              <button type="button" class="records-header-button" @click="openProp('Connection strength', $event)">
                <span class="records-header-icon">
                  <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <circle cx="12" cy="12" r="9" />
                    <path d="m8.5 12 2.4 2.4 4.6-4.9" />
                  </svg>
                </span>
                <span class="truncate">Connection strength</span>
                <span
                  role="button"
                  tabindex="0"
                  aria-label="Sort by Connection strength"
                  class="records-sort"
                  :class="{ 'is-visible': sort.key === 'strength' }"
                  :style="{ transform: sort.key === 'strength' && sort.dir === -1 ? 'rotate(180deg)' : undefined }"
                  @click.stop="toggleSort('strength')"
                  @keydown.enter.prevent.stop="toggleSort('strength')"
                  @keydown.space.prevent.stop="toggleSort('strength')"
                >
                  <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M12 5v14M5 12l7 7 7-7" />
                  </svg>
                </span>
              </button>
              <span
                role="separator"
                aria-orientation="vertical"
                aria-label="Resize Connection strength column"
                class="records-resize-handle"
                :class="{ 'is-resizing': resizingColumn === 'strength' }"
                @pointerdown="startColumnResize('strength', 120, $event)"
              />
            </th>

            <!-- Links header -->
            <th class="records-header-cell" :class="{ 'is-colsel': prop?.col === 'Links' }">
              <button type="button" class="records-header-button" @click="openProp('Links', $event)">
                <span class="records-header-icon">
                  <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M10 13a5 5 0 0 0 7.1.1l2-2a5 5 0 0 0-7.1-7.1l-1.1 1.1" />
                    <path d="M14 11a5 5 0 0 0-7.1-.1l-2 2A5 5 0 0 0 12 20l1.1-1.1" />
                  </svg>
                </span>
                <span class="truncate">Links</span>
              </button>
              <span
                role="separator"
                aria-orientation="vertical"
                aria-label="Resize Links column"
                class="records-resize-handle"
                :class="{ 'is-resizing': resizingColumn === 'links' }"
                @pointerdown="startColumnResize('links', 120, $event)"
              />
            </th>

            <!-- AI Competitors column header -->
            <th
              v-if="aiAdded"
              ref="aiThRef"
              class="records-header-cell"
              :class="{ 'is-colsel': prop?.col === AI_LABEL }"
            >
              <button type="button" class="records-header-button" @click="openProp(AI_LABEL, $event)">
                <span class="records-header-icon">
                  <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M4 6h16M4 12h10M4 18h7" />
                  </svg>
                </span>
                <span class="truncate">{{ AI_LABEL }}</span>
              </button>
              <span
                role="separator"
                aria-orientation="vertical"
                aria-label="Resize Competitors column"
                class="records-resize-handle"
                :class="{ 'is-resizing': resizingColumn === 'ai' }"
                @pointerdown="startColumnResize('ai', 140, $event)"
              />
            </th>

            <!-- + New property & options column -->
            <th class="records-header-cell">
              <div class="records-header-actions">
                <button
                  type="button"
                  aria-label="New property"
                  data-recpop
                  class="records-header-ico-btn"
                  @click="openAddMenu"
                >
                  <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                    <path d="M12 5v14M5 12h14" />
                  </svg>
                </button>
                <button
                  type="button"
                  aria-label="Table options"
                  :aria-expanded="!!tableMenuOpen"
                  data-recpop
                  class="records-header-ico-btn is-muted"
                  @click="openTableMenu"
                >
                  <svg width="15" height="15" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                    <circle cx="5" cy="12" r="1.6" />
                    <circle cx="12" cy="12" r="1.6" />
                    <circle cx="19" cy="12" r="1.6" />
                  </svg>
                </button>
              </div>
            </th>
          </tr>
        </thead>

        <tbody>
          <tr
            v-for="(row, index) in visibleRows"
            :key="row.id"
            class="records-row"
            :class="{ 'is-selected': selected.has(row.id) }"
          >
            <!-- Sticky company cell -->
            <td
              class="records-cell records-sticky-cell records-company-cell"
              :class="{ 'is-colsel': prop?.col === 'Company' }"
            >
              <span class="records-rownum">{{ index + 1 }}</span>
              <label class="records-checkbox" :title="`Select ${row.name}`" @click.stop>
                <input
                  type="checkbox"
                  :checked="selected.has(row.id)"
                  :aria-label="`Select ${row.name}`"
                  @change="toggleRow(row.id)"
                />
                <span class="records-checkbox-box" :class="{ 'is-active': selected.has(row.id) }">
                  <svg v-if="selected.has(row.id)" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="m5 12 4 4L19 6" />
                  </svg>
                </span>
              </label>
              <span class="records-company-mark">{{ row.name.slice(0, 1).toUpperCase() }}</span>
              <a
                :href="row.website ? `https://${row.website}` : '#'"
                target="_blank"
                rel="noreferrer"
                :title="row.name"
                class="records-company-name"
                :class="{ 'has-link': !!row.website }"
                @click="!row.website && $event.preventDefault()"
              >
                {{ row.name }}
              </a>
            </td>

            <!-- Categories cell -->
            <td class="records-cell" :class="{ 'is-colsel': prop?.col === 'Categories' }">
              <span v-if="isCalc('Categories', index)" class="records-calc">
                <span class="records-muted">Calculating…</span>
                <span class="records-pulse" />
              </span>
              <RecordsTagList v-else :tags="row.tags" />
            </td>

            <!-- Last interaction cell -->
            <td
              class="records-cell"
              :class="{
                'records-muted': row.last === 'No contact',
                'is-colsel': prop?.col === 'Last interaction',
              }"
            >
              <span v-if="isCalc('Last interaction', index)" class="records-calc">
                <span class="records-muted">Calculating…</span>
                <span class="records-pulse" />
              </span>
              <template v-else>{{ row.last }}</template>
            </td>

            <!-- Connection strength cell -->
            <td class="records-cell" :class="{ 'is-colsel': prop?.col === 'Connection strength' }">
              <span v-if="isCalc('Connection strength', index)" class="records-calc">
                <span class="records-muted">Calculating…</span>
                <span class="records-pulse" />
              </span>
              <span v-else class="records-strength">
                <span
                  class="records-strength-dot"
                  :style="{ background: STRENGTH_META[row.strength].color }"
                />
                {{ STRENGTH_META[row.strength].label }}
              </span>
            </td>

            <!-- Links cell -->
            <td class="records-cell" :class="{ 'is-colsel': prop?.col === 'Links' }">
              <span v-if="isCalc('Links', index)" class="records-calc">
                <span class="records-muted">Calculating…</span>
                <span class="records-pulse" />
              </span>
              <a
                v-else-if="row.website"
                class="records-link"
                :href="`https://${row.website}`"
                :title="row.website"
                target="_blank"
                rel="noreferrer"
              >
                <span class="records-link-label">{{ row.website }}</span>
                <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                  <path d="M14 5h5v5M19 5l-8 8" />
                </svg>
              </a>
              <span v-else class="records-muted">—</span>
            </td>

            <!-- AI Competitors cell -->
            <td
              v-if="aiAdded"
              class="records-cell"
              :class="{ 'is-colsel': prop?.col === AI_LABEL }"
            >
              <template v-if="calc?.col === AI_LABEL">
                <template v-if="index < calc.resolved">{{ competitorsFor(index) }}</template>
                <span v-else class="records-calc">
                  <span class="records-muted">Calculating…</span>
                  <span class="records-pulse" />
                </span>
              </template>
              <template v-else-if="aiDone">{{ competitorsFor(index) }}</template>
              <span v-else class="records-muted">—</span>
            </td>

            <td class="records-cell" />
          </tr>
        </tbody>

        <tfoot>
          <tr class="records-calculation-row">
            <td class="records-cell records-sticky-cell">
              <span class="records-footer-value records-calculation-label">
                <span class="records-calculation-number tabular-nums">{{ rows.length }}</span> count
              </span>
            </td>
            <td class="records-cell">
              <button type="button" class="records-add-calculation" @click="addAiProperty">
                <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true">
                  <path d="M12 5v14M5 12h14" />
                </svg>
                Add calculation
              </button>
            </td>
            <td class="records-cell records-muted">
              <span class="records-footer-value">—</span>
            </td>
            <td class="records-cell">
              <span class="records-footer-value records-average">
                <span class="records-strength-dot" style="background: var(--aui-warning)" />
                {{ averageStrengthPct }}% average
              </span>
            </td>
            <td class="records-cell">
              <span class="records-footer-value records-muted">{{ linksCount }} links</span>
            </td>
            <td v-if="aiAdded" class="records-cell records-muted">
              <span class="records-footer-value">
                {{ aiDone ? `${rows.length} filled` : "—" }}
              </span>
            </td>
            <td class="records-cell" />
          </tr>
        </tfoot>
      </table>
    </div>

    <!-- Portaled Property Config Popover -->
    <Teleport to="body">
      <div
        v-if="prop && activeMeta"
        data-recpop
        class="rec-popover rec-prop-pop"
        :class="{ 'flip-sub': prop.flipSub }"
        :style="{ top: `${prop.y}px`, left: `${prop.x}px` }"
      >
        <div class="rec-pop-title">{{ prop.col }}</div>

        <!-- Type row -->
        <div class="rec-cfg-row">
          <span class="rec-cfg-label">Type</span>
          <button
            type="button"
            aria-haspopup="menu"
            :aria-expanded="configMenu === 'type'"
            class="rec-cfg-trigger"
            @click="configMenu = configMenu === 'type' ? null : 'type'"
          >
            <span>{{ activeMeta.type }}</span>
            <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="var(--aui-ink-3)" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="M9 6l6 6-6 6" />
            </svg>
          </button>

          <div v-if="configMenu === 'type'" role="menu" aria-label="Property type" class="rec-submenu">
            <div class="rec-submenu-label">Property type</div>
            <AuiGlideMenu radius="control" gap="1px">
              <button
                v-for="t in NEW_PROPERTY_TYPES"
                :key="t"
                data-menu-row
                type="button"
                role="menuitemradio"
                :aria-checked="activeMeta.type === t"
                class="rec-sub-row"
                @click="selectPropType(t)"
              >
                <span class="rec-sub-text">{{ t }}</span>
                <span v-if="activeMeta.type === t" class="rec-sub-check">✓</span>
              </button>
            </AuiGlideMenu>
          </div>
        </div>

        <!-- Tool row -->
        <div class="rec-cfg-row">
          <span class="rec-cfg-label">Tool</span>
          <button
            type="button"
            aria-haspopup="menu"
            :aria-expanded="configMenu === 'tool'"
            class="rec-cfg-trigger"
            @click="configMenu = configMenu === 'tool' ? null : 'tool'"
          >
            <svg
              v-if="activeMeta.toolKind === 'model'"
              width="14"
              height="14"
              viewBox="0 0 24 24"
              fill="var(--aui-accent)"
              aria-hidden="true"
            >
              <path d="M12 3l1.7 5.1a2 2 0 0 0 1.2 1.2L20 11l-5.1 1.7a2 2 0 0 0-1.2 1.2L12 19l-1.7-5.1a2 2 0 0 0-1.2-1.2L4 11l5.1-1.7a2 2 0 0 0 1.2-1.2z" />
            </svg>
            <svg
              v-else-if="activeMeta.toolKind === 'web'"
              width="14"
              height="14"
              viewBox="0 0 24 24"
              fill="none"
              stroke="var(--aui-ink-2)"
              stroke-width="1.8"
              stroke-linecap="round"
              stroke-linejoin="round"
              aria-hidden="true"
            >
              <circle cx="12" cy="12" r="9" />
              <path d="M3 12h18M12 3a13.5 13.5 0 0 1 3.5 9 13.5 13.5 0 0 1-3.5 9 13.5 13.5 0 0 1-3.5-9A13.5 13.5 0 0 1 12 3z" />
            </svg>
            <svg
              v-else
              width="14"
              height="14"
              viewBox="0 0 24 24"
              fill="none"
              stroke="var(--aui-ink-2)"
              stroke-width="1.8"
              stroke-linecap="round"
              stroke-linejoin="round"
              aria-hidden="true"
            >
              <circle cx="12" cy="8" r="4" />
              <path d="M4 21v-1a6 6 0 0 1 6-6h4a6 6 0 0 1 6 6v1" />
            </svg>
            <span>{{ activeMeta.tool }}</span>
            <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="var(--aui-ink-3)" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="M9 6l6 6-6 6" />
            </svg>
          </button>

          <div v-if="configMenu === 'tool'" role="menu" aria-label="Model" class="rec-submenu">
            <div class="rec-submenu-label">Model</div>
            <AuiGlideMenu radius="control" gap="1px">
              <button
                v-for="m in MODEL_OPTIONS"
                :key="m"
                data-menu-row
                type="button"
                role="menuitemradio"
                :aria-checked="activeMeta.tool === m"
                class="rec-sub-row"
                @click="selectPropTool(m)"
              >
                <svg width="14" height="14" viewBox="0 0 24 24" fill="var(--aui-accent)" aria-hidden="true">
                  <path d="M12 3l1.7 5.1a2 2 0 0 0 1.2 1.2L20 11l-5.1 1.7a2 2 0 0 0-1.2 1.2L12 19l-1.7-5.1a2 2 0 0 0-1.2-1.2L4 11l5.1-1.7a2 2 0 0 0 1.2-1.2z" />
                </svg>
                <span class="rec-sub-text">{{ m }}</span>
                <span v-if="activeMeta.tool === m" class="rec-sub-check">✓</span>
              </button>
            </AuiGlideMenu>
          </div>
        </div>

        <!-- Grounding row -->
        <div class="rec-cfg-row">
          <span class="rec-cfg-label">Grounding</span>
          <span class="rec-grounding-ctrl">
            <AuiSwitch v-model="grounding" label="Grounding" />
            <button
              type="button"
              aria-label="About grounding"
              :aria-expanded="groundingHelpOpen"
              class="rec-help-btn"
              @click="groundingHelpOpen = !groundingHelpOpen"
            >
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <circle cx="12" cy="12" r="9" />
                <path d="M12 8h.01M11 12h1v4h1" />
              </svg>
            </button>
          </span>

          <div v-if="groundingHelpOpen" class="rec-grounding-tip" role="status">
            Grounding lets the model verify generated values against connected sources.
          </div>
        </div>

        <!-- Inputs row -->
        <div class="rec-cfg-row">
          <span class="rec-cfg-label">Inputs</span>
          <button
            type="button"
            aria-haspopup="menu"
            :aria-expanded="configMenu === 'inputs'"
            class="rec-cfg-trigger is-inputs"
            @click="configMenu = configMenu === 'inputs' ? null : 'inputs'"
          >
            <template v-if="selectedInputs.length > 0">
              <span class="rec-input-chips">
                <span v-for="inp in selectedInputs.slice(0, 2)" :key="inp" class="rec-accent-chip">
                  {{ inp }}
                </span>
                <span v-if="selectedInputs.length > 2" class="rec-more-inputs">
                  +{{ selectedInputs.length - 2 }}
                </span>
              </span>
            </template>
            <span v-else class="rec-muted-text">Select inputs</span>
            <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="var(--aui-ink-3)" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="M9 6l6 6-6 6" />
            </svg>
          </button>

          <div v-if="configMenu === 'inputs'" role="menu" aria-label="Calculation inputs" class="rec-submenu is-wide">
            <div class="rec-submenu-label">Use values from</div>
            <AuiGlideMenu radius="control" gap="1px">
              <button
                v-for="opt in INPUT_OPTIONS.filter((x) => x !== prop?.col)"
                :key="opt"
                data-menu-row
                type="button"
                role="menuitemcheckbox"
                :aria-checked="selectedInputs.includes(opt)"
                class="rec-sub-row"
                @click="toggleInputSelection(opt)"
              >
                <span class="rec-sub-check-box" :class="{ checked: selectedInputs.includes(opt) }">
                  <svg v-if="selectedInputs.includes(opt)" width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="m5 12 4 4L19 6" />
                  </svg>
                </span>
                <span class="rec-sub-text">{{ opt }}</span>
              </button>
            </AuiGlideMenu>
          </div>
        </div>

        <!-- Prompt editable box -->
        <div
          contenteditable="true"
          role="textbox"
          :aria-label="`${prop.col} calculation prompt`"
          aria-multiline="true"
          class="rec-prompt-box"
        >
          <span v-if="activeMeta.prompt" class="rec-prompt-ink">
            {{ activeMeta.prompt.before }}<span
              v-if="activeMeta.prompt.chip"
              contenteditable="false"
              class="rec-accent-chip"
            >{{ activeMeta.prompt.chip }}</span>{{ activeMeta.prompt.after }}
          </span>
          <span v-else class="rec-muted-text">Set a prompt (press @ to mention an input)</span>
        </div>

        <button
          type="button"
          :disabled="!!calc"
          class="rec-calc-btn"
          @click="runCalculation"
        >
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M21 12a9 9 0 1 1-2.64-6.36M21 3v6h-6" />
          </svg>
          Go calculate
        </button>

        <AuiGlideMenu radius="control" gap="2px" class="rec-pop-actions">
          <button
            data-menu-row
            type="button"
            :aria-pressed="pinnedColumns.has(prop.col)"
            class="rec-pop-act-row"
            @click="togglePin"
          >
            <span class="rec-act-ico" :class="{ pinned: pinnedColumns.has(prop.col) }">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M12 17v5M8 3h8l-1 7 3 3H6l3-3-1-7z" />
              </svg>
            </span>
            <span>{{ pinnedColumns.has(prop.col) ? "Unpin" : "Pin" }}</span>
          </button>

          <button
            data-menu-row
            type="button"
            :aria-expanded="moreSettingsOpen"
            class="rec-pop-act-row"
            @click="moreSettingsOpen = !moreSettingsOpen"
          >
            <span class="rec-act-ico">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <circle cx="12" cy="12" r="3" />
                <path d="M12 2v3M12 19v3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M2 12h3M19 12h3M4.9 19.1 7 17M17 7l2.1-2.1" />
              </svg>
            </span>
            <span class="flex-1">More settings</span>
            <svg
              width="12"
              height="12"
              viewBox="0 0 24 24"
              fill="none"
              stroke="var(--aui-ink-3)"
              stroke-width="2.2"
              stroke-linecap="round"
              stroke-linejoin="round"
              class="rec-more-chev"
              :class="{ open: moreSettingsOpen }"
              aria-hidden="true"
            >
              <path d="M9 6l6 6-6 6" />
            </svg>
          </button>

          <button
            v-if="prop.col === AI_LABEL"
            data-menu-row
            type="button"
            class="rec-pop-act-row"
            @click="hideAiColumn"
          >
            <span class="rec-act-ico">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M10.6 5.1A9.8 9.8 0 0 1 12 5c7 0 10 7 10 7a16.3 16.3 0 0 1-2.1 3M6.6 6.6A16 16 0 0 0 2 12s3 7 10 7a9.7 9.7 0 0 0 5.4-1.6M3 3l18 18" />
                <path d="M9.9 9.9a3 3 0 0 0 4.2 4.2" />
              </svg>
            </span>
            <span>Hide from view</span>
          </button>
        </AuiGlideMenu>

        <div v-if="moreSettingsOpen" class="rec-advanced">
          <div class="rec-submenu-label">Behavior</div>
          <div class="rec-cfg-row">
            <span class="rec-cfg-label">Required value</span>
            <AuiSwitch v-model="advancedSettings.required" label="Required value" />
          </div>
          <div class="rec-cfg-row">
            <span class="rec-cfg-label">Allow empty results</span>
            <AuiSwitch v-model="advancedSettings.allowEmpty" label="Allow empty results" />
          </div>
          <div class="rec-cfg-row">
            <span class="rec-cfg-label">Show confidence</span>
            <AuiSwitch v-model="advancedSettings.confidence" label="Show confidence" />
          </div>
        </div>
      </div>

      <!-- New property type menu -->
      <div
        v-if="addOpen"
        data-recpop
        class="rec-popover rec-add-pop"
        :style="{ top: `${addOpen.y}px`, left: `${addOpen.x}px` }"
      >
        <div class="rec-submenu-label">New property</div>
        <AuiGlideMenu radius="control" gap="1px">
          <button
            v-for="t in NEW_PROPERTY_TYPES"
            :key="t"
            data-menu-row
            type="button"
            class="rec-add-row"
            @click="addAiProperty"
          >
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="var(--aui-ink-2)" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="M4 6h16M4 12h10M4 18h7" />
            </svg>
            <span>{{ t }}</span>
          </button>
        </AuiGlideMenu>
      </div>

      <!-- Table options menu -->
      <div
        v-if="tableMenuOpen"
        data-recpop
        class="rec-popover rec-table-pop"
        :style="{ top: `${tableMenuOpen.y}px`, left: `${tableMenuOpen.x}px` }"
      >
        <div class="rec-submenu-label">Table options</div>
        <AuiGlideMenu radius="control" gap="1px">
          <button
            data-menu-row
            type="button"
            class="rec-add-row"
            @click="openAddFromTableMenu"
          >
            <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="var(--aui-ink-2)" stroke-width="2" stroke-linecap="round" aria-hidden="true">
              <path d="M12 5v14M5 12h14" />
            </svg>
            <span>Add property</span>
          </button>
          <button data-menu-row type="button" class="rec-add-row" @click="compactColumns">
            <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="var(--aui-ink-2)" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="M4 8h16M7 4 3 8l4 4M17 4l4 4-4 4M4 16h16" />
            </svg>
            <span>Compact columns</span>
          </button>
          <button data-menu-row type="button" class="rec-add-row" @click="resetColumns">
            <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="var(--aui-ink-2)" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="M3 12a9 9 0 1 0 3-6.7M3 4v6h6" />
            </svg>
            <span>Reset column widths</span>
          </button>
          <div class="rec-divider" />
          <button data-menu-row type="button" class="rec-add-row" @click="clearSelection">
            <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="var(--aui-ink-2)" stroke-width="1.8" stroke-linecap="round" aria-hidden="true">
              <path d="M5 5l14 14M19 5 5 19" />
            </svg>
            <span>Clear selection</span>
          </button>
        </AuiGlideMenu>
      </div>
    </Teleport>
  </div>
</template>

<style scoped>
.records-shell {
  width: 100%;
  min-width: 0;
  overflow: hidden;
  border: 1px solid var(--aui-line);
  border-radius: var(--aui-radius-card);
  background: var(--aui-surface);
  box-shadow: 0 1px 2px oklch(0 0 0 / 0.06);
}

.records-shell.is-fill {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-height: 0;
  height: 100%;
  border: 0;
  border-radius: 0;
  box-shadow: none;
}

.records-scroll {
  max-height: 438px;
  overflow: auto;
  overscroll-behavior: none;
  scrollbar-color: var(--aui-line-strong) transparent;
  scrollbar-gutter: stable;
}

.records-shell.is-fill .records-scroll {
  max-height: none;
  flex: 1;
}

.records-table {
  width: 100%;
  min-width: 990px;
  border-collapse: separate;
  border-spacing: 0;
  color: var(--aui-ink);
  font-size: 13px;
  font-weight: 500;
  table-layout: fixed;
}

.records-table th,
.records-table td {
  border-right: 1px solid var(--aui-grid-line);
  border-bottom: 1px solid var(--aui-grid-line);
  text-align: left;
  vertical-align: middle;
}

.records-table tr > :last-child {
  border-right: 0;
}

.records-table thead th {
  position: sticky;
  z-index: 5;
  top: 0;
  height: 35px;
  background: var(--aui-surface);
  color: var(--aui-ink-2);
  font-size: 12.5px;
  font-weight: 500;
}

.records-header-cell {
  padding: 0;
}

.records-header-cell.records-sticky-cell {
  z-index: 7;
}

.records-resize-handle {
  position: absolute;
  z-index: 12;
  top: 0;
  right: -6px;
  width: 12px;
  height: 100%;
  cursor: col-resize;
  touch-action: none;
}

.records-resize-handle::after {
  position: absolute;
  top: 7px;
  bottom: 7px;
  left: 5px;
  width: 2px;
  border-radius: 99px;
  background: var(--aui-accent);
  content: "";
  opacity: 0;
  transform: scaleY(0.65);
  transition: opacity 120ms ease-out, transform 150ms var(--aui-ease-out-strong);
}

.records-resize-handle:hover::after,
.records-resize-handle.is-resizing::after {
  opacity: 1;
  transform: scaleY(1);
}

.records-header-button,
.records-company-header {
  width: 100%;
  height: 35px;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 0 12px;
}

.records-company-header {
  padding-left: 6px;
  cursor: pointer;
}

.records-header-button {
  color: var(--aui-ink-2);
  text-align: left;
  transition: background-color 120ms ease-out, color 120ms ease-out;
}

.records-header-button:hover {
  background: var(--aui-hover);
  color: var(--aui-ink);
}

.records-header-icon {
  display: inline-flex;
  flex-shrink: 0;
  color: var(--aui-ink-3);
}

.records-sort {
  display: inline-flex;
  flex-shrink: 0;
  margin-left: auto;
  opacity: 0;
  transition: opacity 120ms ease-out, transform 160ms var(--aui-ease-out-strong);
}

.records-header-button:hover .records-sort,
.records-sort.is-visible {
  opacity: 1;
}

.records-header-actions {
  display: flex;
  height: 35px;
  align-items: center;
  gap: 4px;
  padding: 0 8px;
}

.records-header-ico-btn {
  display: flex;
  width: 28px;
  height: 28px;
  align-items: center;
  justify-content: center;
  border-radius: 7px;
  color: var(--aui-ink-2);
  transition: background-color 100ms ease, color 100ms ease;
}

.records-header-ico-btn.is-muted {
  color: var(--aui-ink-3);
}

.records-header-ico-btn:hover {
  background: var(--aui-hover);
  color: var(--aui-ink);
}

/* Checkboxes & spreadsheet gutter */
.records-checkbox {
  position: relative;
  display: inline-flex;
  width: 24px;
  height: 24px;
  flex: 0 0 24px;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-chip);
}

.records-checkbox input {
  position: absolute;
  width: 1px;
  height: 1px;
  opacity: 0;
}

.records-checkbox-box {
  display: inline-flex;
  width: 18px;
  height: 18px;
  align-items: center;
  justify-content: center;
  border: 1px solid oklch(0.845 0.011 247.953);
  border-radius: 6px;
  color: oklch(0.446 0.018 251.343);
  background: oklch(1 0 0);
  transition: border-color 140ms ease, background-color 140ms ease, transform 140ms var(--aui-ease-out-strong);
}

:global(.dark) .records-checkbox-box {
  border-color: oklch(0.45 0.017 254.711);
  color: oklch(0.917 0.007 247.901);
  background: oklch(0.346 0.015 252.294);
}

.records-checkbox:hover .records-checkbox-box {
  border-color: oklch(0.773 0.016 251.194);
  background: oklch(0.966 0.003 228.784);
}

:global(.dark) .records-checkbox:hover .records-checkbox-box {
  border-color: oklch(0.521 0.019 254);
  background: oklch(0.391 0.016 251.761);
}

.records-checkbox-box.is-active {
  border-color: var(--aui-accent) !important;
  color: #ffffff !important;
  background: var(--aui-accent) !important;
}

.records-checkbox-dash {
  width: 8px;
  height: 1.5px;
  border-radius: 99px;
  background: #ffffff;
}

.records-cell {
  height: 35px;
  padding: 0 8px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.records-sticky-cell {
  position: sticky;
  left: 0;
  z-index: 2;
  background: var(--aui-surface);
  box-shadow: 5px 0 8px -10px oklch(0 0 0 / 0.4);
}

.records-company-cell {
  display: flex;
  align-items: center;
  gap: 4px;
  padding-left: 6px;
}

.records-row > .records-cell {
  transition: background-color 120ms ease-out, color 120ms ease-out;
}

.records-row:hover > .records-cell {
  background: var(--aui-hover);
}

.records-row.is-selected > .records-cell {
  background: color-mix(in srgb, var(--aui-accent) 7%, var(--aui-surface));
}

.records-rownum {
  display: inline-flex;
  width: 24px;
  height: 24px;
  flex: 0 0 24px;
  align-items: center;
  justify-content: center;
  color: var(--aui-ink-3);
  font-size: 11.5px;
  font-variant-numeric: tabular-nums;
}

.records-row .records-checkbox {
  display: none;
}

.records-row:hover .records-rownum,
.records-row.is-selected .records-rownum {
  display: none;
}

.records-row:hover .records-checkbox,
.records-row.is-selected .records-checkbox {
  display: inline-flex;
}

/* Selected column accent highlight */
.records-table th.is-colsel {
  background: color-mix(in srgb, var(--aui-accent) 8%, var(--aui-surface));
  box-shadow: inset 0 2px 0 var(--aui-accent);
}

th.is-colsel .records-header-button,
th.is-colsel .records-company-header,
th.is-colsel .records-header-icon {
  color: var(--aui-accent-ink);
}

.records-table td.is-colsel {
  background: color-mix(in srgb, var(--aui-accent) 4%, var(--aui-surface));
}

.records-row:hover > td.is-colsel {
  background: color-mix(in srgb, var(--aui-accent) 8%, var(--aui-surface));
}

.records-row.is-selected > td.is-colsel {
  background: color-mix(in srgb, var(--aui-accent) 10%, var(--aui-surface));
}

.records-company-mark {
  display: inline-flex;
  width: 20px;
  height: 20px;
  flex: 0 0 20px;
  align-items: center;
  justify-content: center;
  border-radius: 6px;
  color: var(--aui-ink-2);
  background: var(--aui-field);
  font-size: 10px;
  font-weight: 500;
}

.records-company-name {
  min-width: 0;
  overflow: hidden;
  color: var(--aui-ink);
  font-size: 13px;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.records-company-name.has-link:hover {
  color: var(--aui-accent-ink);
  text-decoration: underline;
  text-underline-offset: 3px;
}

.records-calc {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.records-pulse {
  width: 8px;
  height: 8px;
  flex: 0 0 8px;
  border-radius: 9999px;
  background: var(--aui-accent);
  animation: aui-records-pulse 1.1s ease-in-out infinite;
}

.records-muted {
  color: var(--aui-ink-3);
}

.records-strength {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  color: var(--aui-ink-2);
}

.records-strength-dot {
  display: inline-block;
  width: 8px;
  height: 8px;
  flex: 0 0 8px;
  border-radius: 9999px;
}

.records-link {
  display: inline-flex;
  max-width: 100%;
  align-items: center;
  gap: 5px;
  overflow: hidden;
  color: var(--aui-accent-ink);
  text-decoration: underline;
  text-decoration-color: color-mix(in srgb, currentColor 35%, transparent);
  text-underline-offset: 3px;
  transition: color 120ms ease;
}

.records-link:hover {
  color: var(--aui-ink);
  text-decoration-color: currentColor;
}

.records-link-label {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* Sticky calculation footer */
.records-table tfoot td {
  position: sticky;
  z-index: 4;
  bottom: 0;
  height: 35px;
  background: var(--aui-inset);
  color: var(--aui-ink-2);
  font-size: 13px;
  font-weight: 500;
  line-height: 1;
}

.records-table tfoot .records-sticky-cell {
  z-index: 6;
  background: var(--aui-inset);
}

.records-footer-value {
  display: inline-flex;
  height: 35px;
  align-items: center;
}

.records-calculation-label {
  color: var(--aui-ink-2);
}

.records-calculation-number {
  margin-right: 4px;
  color: var(--aui-ink);
}

.records-add-calculation {
  display: inline-flex;
  height: 35px;
  align-items: center;
  gap: 6px;
  color: var(--aui-ink-3);
  font-size: 13px;
  font-weight: 500;
  transition: color 120ms ease;
}

.records-add-calculation:hover {
  color: var(--aui-ink);
}

.records-average {
  gap: 7px;
  color: var(--aui-ink-2);
}

.truncate {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.flex-1 {
  flex: 1;
}

/* Portaled popovers */
.rec-popover {
  position: fixed;
  z-index: 50;
  border-radius: var(--aui-radius-window);
  background: var(--aui-surface);
  box-shadow: var(--aui-shadow-overlay);
  animation: aui-pop-in 160ms var(--aui-ease-out-strong) both;
  transform-origin: top left;
}

.rec-prop-pop {
  width: 320px;
  padding: 12px 12px 6px;
}

.rec-add-pop {
  width: 260px;
  padding: 6px;
}

.rec-table-pop {
  width: 220px;
  padding: 6px;
  transform-origin: top right;
}

.rec-pop-title {
  padding-bottom: 8px;
  font-size: 13.5px;
  font-weight: 500;
  color: var(--aui-ink);
}

.rec-cfg-row {
  position: relative;
  display: flex;
  height: 32px;
  align-items: center;
  justify-content: space-between;
}

.rec-cfg-label {
  font-size: 13px;
  color: var(--aui-ink-3);
}

.rec-cfg-trigger {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  border-radius: var(--aui-radius-chip);
  padding: 4px 6px;
  font-size: 13px;
  font-weight: 500;
  color: var(--aui-ink);
  transition: background-color 100ms ease;
}

.rec-cfg-trigger:hover {
  background: var(--aui-hover);
}

.rec-cfg-trigger.is-inputs {
  max-width: 220px;
  font-weight: 400;
}

.rec-grounding-ctrl {
  display: inline-flex;
  align-items: center;
  gap: 8px;
}

.rec-help-btn {
  display: flex;
  width: 24px;
  height: 24px;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-chip);
  color: var(--aui-ink-3);
  transition: background-color 100ms ease, color 100ms ease;
}

.rec-help-btn:hover {
  background: var(--aui-hover);
  color: var(--aui-ink);
}

.rec-grounding-tip {
  position: absolute;
  right: 0;
  top: 30px;
  z-index: 30;
  width: 230px;
  border-radius: var(--aui-radius-card);
  padding: 10px 12px;
  font-size: 12px;
  line-height: 1.55;
  color: var(--aui-tooltip-fg);
  background: var(--aui-tooltip-bg);
  box-shadow: var(--aui-shadow-overlay);
}

.rec-input-chips {
  display: inline-flex;
  min-width: 0;
  align-items: center;
  gap: 4px;
}

.rec-accent-chip {
  display: inline-block;
  max-width: 96px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  vertical-align: middle;
  border-radius: 5px;
  background: var(--aui-accent-tint);
  padding: 1px 6px;
  font-size: 12px;
  font-weight: 500;
  color: var(--aui-accent-ink);
}

.rec-more-inputs {
  font-size: 11px;
  font-weight: 500;
  color: var(--aui-ink-3);
}

.rec-muted-text {
  color: var(--aui-ink-3);
}

.rec-submenu {
  position: absolute;
  left: 100%;
  top: 0;
  z-index: 30;
  margin-left: 14px;
  width: 210px;
  border-radius: 12px;
  background: var(--aui-surface);
  padding: 6px;
  box-shadow: var(--aui-shadow-overlay);
  animation: aui-pop-in 140ms var(--aui-ease-out-strong) both;
  transform-origin: top left;
}

.rec-submenu.is-wide {
  width: 220px;
}

.flip-sub .rec-submenu {
  left: auto;
  right: 100%;
  margin-left: 0;
  margin-right: 14px;
  transform-origin: top right;
}

.rec-submenu-label {
  padding: 4px 8px 6px;
  font-size: 11.5px;
  font-weight: 500;
  color: var(--aui-ink-3);
}

.rec-sub-row {
  position: relative;
  z-index: 10;
  display: flex;
  height: 32px;
  width: 100%;
  align-items: center;
  gap: 8px;
  border-radius: var(--aui-radius-control);
  padding: 0 8px;
  text-align: left;
  font-size: 13px;
  font-weight: 500;
  color: var(--aui-ink);
}

.rec-sub-text {
  min-width: 0;
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.rec-sub-check {
  font-size: 12px;
  color: var(--aui-ink);
}

.rec-sub-check-box {
  display: inline-flex;
  width: 16px;
  height: 16px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: 5px;
  border: 1px solid var(--aui-line-strong);
  color: transparent;
}

.rec-sub-check-box.checked {
  border-color: var(--aui-accent);
  background: var(--aui-accent);
  color: #ffffff;
}

.rec-prompt-box {
  margin-top: 8px;
  min-height: 84px;
  cursor: text;
  border-radius: var(--aui-radius-card);
  background: var(--aui-inset);
  padding: 12px;
  font-size: 13px;
  line-height: 1.6;
  box-shadow: var(--aui-shadow-hairline);
  transition: box-shadow 150ms ease;
}

.rec-prompt-box:focus {
  box-shadow: 0 0 0 2px var(--aui-accent);
}

.rec-prompt-ink {
  color: var(--aui-ink);
}

.rec-calc-btn {
  margin-top: 10px;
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

.rec-calc-btn:hover {
  background: var(--aui-hover);
}

.rec-calc-btn:active {
  transform: scale(0.98);
}

.rec-calc-btn:disabled {
  opacity: 0.6;
}

.rec-pop-actions {
  margin-top: 12px;
  border-top: 1px solid var(--aui-line);
  padding-top: 8px;
}

.rec-pop-act-row {
  position: relative;
  z-index: 10;
  display: flex;
  height: 32px;
  width: 100%;
  align-items: center;
  gap: 10px;
  border-radius: var(--aui-radius-control);
  padding: 0 6px;
  text-align: left;
  font-size: 13px;
  color: var(--aui-ink);
}

.rec-act-ico {
  display: inline-flex;
  color: var(--aui-ink-2);
}

.rec-act-ico.pinned {
  color: var(--aui-accent);
}

.rec-more-chev {
  transition: transform 150ms ease;
}

.rec-more-chev.open {
  transform: rotate(90deg);
}

.rec-advanced {
  margin-top: 8px;
  border-top: 1px solid var(--aui-line);
  padding-top: 8px;
  animation: aui-fade-up 160ms var(--aui-ease-out-strong) both;
}

.rec-add-row {
  position: relative;
  z-index: 10;
  display: flex;
  height: 36px;
  width: 100%;
  align-items: center;
  gap: 10px;
  border-radius: var(--aui-radius-control);
  padding: 0 8px;
  text-align: left;
  font-size: 13px;
  color: var(--aui-ink);
}

.rec-divider {
  margin: 4px 0;
  height: 1px;
  background: var(--aui-line);
}
</style>
