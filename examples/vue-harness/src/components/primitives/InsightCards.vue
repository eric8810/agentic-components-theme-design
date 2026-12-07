<script setup lang="ts">
import { computed, ref } from "vue";

/* ─────────────────────────────────────────────────────────
 * INSIGHT CARDS
 * 3-page carousel ("Insights 3 ‹ ›"):
 *  1. Compare: smooth Catmull-Rom dual SVG curve + interactive crosshair tooltip
 *  2. Anomaly: Spend / Usage toggleable SVG line chart + threshold + crosshair tooltip
 *  3. Allocation: hero figure + interactive 3-segment pill bar + legend
 * Zero external chart library dependency.
 * ───────────────────────────────────────────────────────── */

const emit = defineEmits<{
  followUp: [prompt: string];
}>();

const formatPercent = (v: number) => `${v > 0 ? "+" : ""}${v.toFixed(2)}%`;
const formatMoney = (v: number) => `$${Math.round(v).toLocaleString("en-US")}`;

/* Catmull-Rom dense resample for smooth curves and fluid pointer scrubbing */
function smooth(values: number[], perSegment = 9): number[] {
  if (values.length < 3) return values.slice();
  const out: number[] = [];
  const n = values.length;
  for (let i = 0; i < n - 1; i += 1) {
    const p0 = values[Math.max(0, i - 1)];
    const p1 = values[i];
    const p2 = values[i + 1];
    const p3 = values[Math.min(n - 1, i + 2)];
    for (let s = 0; s < perSegment; s += 1) {
      const t = s / perSegment;
      const t2 = t * t;
      const t3 = t2 * t;
      out.push(
        0.5 *
          (2 * p1 +
            (-p0 + p2) * t +
            (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 +
            (-p0 + 3 * p1 - 3 * p2 + p3) * t3),
      );
    }
  }
  out.push(values[n - 1]);
  return out;
}

const COMPARE_SERIES = [
  {
    name: "Mint Chip",
    values: [-2.9, -3.4, -3.05, -3.86, -3.52, -4.1, -3.82, -4.41],
    sub: "-$2,377.66",
    tone: "red" as const,
    color: "#f68f3c",
    tooltipColor: "var(--aui-warning)",
  },
  {
    name: "Pistachio",
    values: [0.22, 0.58, 0.42, 0.91, 0.76, 1.08, 0.96, 1.15],
    sub: "+$617.22",
    tone: "green" as const,
    color: "#3d9aff",
    tooltipColor: "var(--aui-accent)",
  },
];

const ANOMALY_DATA = {
  spend: [274, 289, 264, 307, 331, 1210, 1718, 2112],
  usage: [18, 19, 17, 21, 22, 58, 81, 96],
};

const ALLOCATION_SEGMENTS = [
  { name: "VAN", label: "Vanilla", pct: 72.5, amount: "$51,785", tone: "warning" as const },
  { name: "CHOC", label: "Chocolate", pct: 22.8, amount: "$16,278", tone: "ink2" as const },
  { name: "MINT", label: "Mint", pct: 4.7, amount: "$3,357", tone: "ink3" as const },
];

const PILLS = [
  "Should I rebalance flavors?",
  "Get tips on cutting freezer costs",
  "If we look at seasonals, what changes?",
];

const page = ref(0);
function movePage(dir: -1 | 1) {
  page.value = (page.value + dir + 3) % 3;
}

/* ── Compare SVG geometry ── */
const SVG_W = 320;
const SVG_H = 166;
const compareDense = COMPARE_SERIES.map((s) => smooth(s.values, 9));
const compareCount = compareDense[0].length;
const compareMin = Math.min(...compareDense.flat()) - 0.55;
const compareMax = Math.max(...compareDense.flat()) + 0.7;

function compareY(v: number): number {
  const padTop = 38;
  const padBottom = 20;
  const ratio = (v - compareMin) / (compareMax - compareMin);
  return padTop + (1 - ratio) * (SVG_H - padTop - padBottom);
}

function compareX(i: number): number {
  return (i / (compareCount - 1)) * SVG_W;
}

const comparePaths = compareDense.map((pts) =>
  pts.map((v, i) => `${i === 0 ? "M" : "L"}${compareX(i).toFixed(2)},${compareY(v).toFixed(2)}`).join(" "),
);

const compareHover = ref<number | null>(null);

function indexFromPointer(event: PointerEvent, count: number): number {
  const el = event.currentTarget as HTMLElement;
  const rect = el.getBoundingClientRect();
  const progress = Math.max(0, Math.min(1, (event.clientX - rect.left) / rect.width));
  return Math.round(progress * (count - 1));
}

/* ── Anomaly SVG geometry ── */
const anomalyMetric = ref<"spend" | "usage">("spend");
const anomalyHover = ref<number | null>(null);

const anomalyValues = computed(() =>
  anomalyMetric.value === "spend" ? ANOMALY_DATA.spend : ANOMALY_DATA.usage,
);
const anomalyThresholdVal = computed(() => (anomalyMetric.value === "spend" ? 2112 : 82));
const anomalyThresholdLabel = computed(() =>
  anomalyMetric.value === "spend" ? "$2,112" : "82 kWh",
);

const anomalyRange = computed(() => {
  const vals = anomalyValues.value;
  const min = Math.min(...vals) * 0.7;
  const max = Math.max(...vals, anomalyThresholdVal.value) * 1.12;
  return { min, max };
});

function anomalyX(i: number, len: number): number {
  return (i / (len - 1)) * SVG_W;
}

function anomalyY(v: number): number {
  const padTop = 34;
  const padBottom = 20;
  const { min, max } = anomalyRange.value;
  const ratio = (v - min) / (max - min);
  return padTop + (1 - ratio) * (SVG_H - padTop - padBottom);
}

const anomalyPath = computed(() => {
  const vals = anomalyValues.value;
  return vals
    .map((v, i) => `${i === 0 ? "M" : "L"}${anomalyX(i, vals.length).toFixed(2)},${anomalyY(v).toFixed(2)}`)
    .join(" ");
});

const anomalyAreaPath = computed(() => {
  const vals = anomalyValues.value;
  if (!vals.length) return "";
  return `${anomalyPath.value} L${SVG_W},${SVG_H} L0,${SVG_H} Z`;
});

const anomalyGridYs = [38, 72, 106, 140];

function formatAnomalyValue(v: number): string {
  return anomalyMetric.value === "spend" ? formatMoney(v) : `${Math.round(v)} kWh`;
}

/* ── Allocation state ── */
const selectedSeg = ref("VAN");
const activeSeg = computed(
  () => ALLOCATION_SEGMENTS.find((s) => s.name === selectedSeg.value) ?? ALLOCATION_SEGMENTS[0],
);
</script>

<template>
  <div class="aui-insights">
    <!-- Pager header -->
    <div class="aui-insights-header">
      <span class="aui-insights-heading">
        <span class="aui-insights-title">Insights</span>
        <span class="aui-insights-count tabular-nums">3</span>
      </span>
      <span class="aui-insights-nav">
        <button
          type="button"
          aria-label="Previous insight"
          class="aui-pager-btn"
          @click="movePage(-1)"
        >
          <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
            <path d="M15 18l-6-6 6-6" />
          </svg>
        </button>
        <button
          type="button"
          aria-label="Next insight"
          class="aui-pager-btn"
          @click="movePage(1)"
        >
          <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
            <path d="M9 6l6 6-6 6" />
          </svg>
        </button>
      </span>
    </div>

    <!-- Page 1: Compare -->
    <div v-if="page === 0" key="compare" class="aui-insight-page">
      <p class="aui-insight-prose">
        The worst performer in your
        <span class="aui-inline-entity">
          <span class="aui-inline-dot is-warning" />@Creamery
        </span>
        is Rocky Road — down
        <code class="font-mono aui-mono-red">-6%</code> or
        <code class="font-mono aui-mono-red">-$2,453.44</code>.
      </p>

      <div class="aui-insight-card">
        <div class="aui-compare-head">
          <div v-for="(s, i) in COMPARE_SERIES" :key="s.name" class="aui-compare-col">
            <span class="aui-compare-name">
              <span class="aui-series-dot" :style="{ background: s.tooltipColor }" />
              {{ s.name }}
            </span>
            <span
              class="aui-compare-val tabular-nums"
              :class="s.tone === 'red' ? 'is-red' : 'is-green'"
            >
              {{ formatPercent(compareDense[i][compareDense[i].length - 1]) }}
            </span>
            <code class="font-mono" :class="s.tone === 'red' ? 'aui-mono-red' : 'aui-mono-green'">
              {{ s.sub }}
            </code>
          </div>
        </div>

        <div class="aui-chart-frame">
          <div class="aui-chart-bar">
            <span class="aui-chart-meta tabular-nums">Trend snapshot</span>
            <span class="aui-chart-pill">Snapshot</span>
          </div>

          <div
            class="aui-chart-stage"
            @pointerdown="compareHover = indexFromPointer($event, compareCount)"
            @pointermove="compareHover = indexFromPointer($event, compareCount)"
            @pointerleave="compareHover = null"
            @pointercancel="compareHover = null"
          >
            <svg :viewBox="`0 0 ${SVG_W} ${SVG_H}`" preserveAspectRatio="none" class="aui-chart-svg" aria-hidden="true">
              <!-- Zero baseline -->
              <line
                x1="0"
                :y1="compareY(0)"
                :x2="SVG_W"
                :y2="compareY(0)"
                stroke="var(--aui-line)"
                stroke-width="1"
                stroke-dasharray="3 3"
              />
              <path
                v-for="(d, i) in comparePaths"
                :key="COMPARE_SERIES[i].name"
                :d="d"
                fill="none"
                :stroke="COMPARE_SERIES[i].color"
                stroke-width="2.25"
                stroke-linecap="round"
                stroke-linejoin="round"
                vector-effect="non-scaling-stroke"
              />
              <template v-if="compareHover !== null">
                <circle
                  v-for="(s, i) in COMPARE_SERIES"
                  :key="`pt-${s.name}`"
                  :cx="compareX(compareHover)"
                  :cy="compareY(compareDense[i][compareHover])"
                  r="4"
                  :fill="s.color"
                  stroke="var(--aui-surface)"
                  stroke-width="2"
                />
              </template>
            </svg>

            <template v-if="compareHover !== null">
              <span
                class="aui-chart-cursor"
                :style="{ left: `${(compareHover / (compareCount - 1)) * 100}%` }"
              />
              <span
                class="aui-chart-tooltip-anchor"
                :style="{
                  left: `${Math.min(Math.max((compareHover / (compareCount - 1)) * 100, 28), 72)}%`,
                }"
              >
                <div class="aui-chart-tooltip tabular-nums">
                  <span v-for="(s, i) in COMPARE_SERIES" :key="s.name" class="aui-tooltip-item">
                    <span class="aui-tooltip-dot" :style="{ background: s.tooltipColor }" />
                    {{ formatPercent(compareDense[i][compareHover]) }}
                  </span>
                </div>
              </span>
            </template>
          </div>
        </div>
      </div>

      <button type="button" class="aui-insight-pill" @click="emit('followUp', PILLS[0])">
        {{ PILLS[0] }}
      </button>
    </div>

    <!-- Page 2: Anomaly -->
    <div v-else-if="page === 1" key="anomaly" class="aui-insight-page">
      <p class="aui-insight-prose">
        Unusually high freezer bill on <span class="aui-strong">Dec 13</span> —
        <code class="font-mono aui-mono-red">+$1,834.66</code> above your average.
      </p>

      <div class="aui-insight-card">
        <div class="aui-anomaly-head">
          <span class="aui-anomaly-title">
            <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="var(--aui-danger)" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round">
              <path d="M12 19V5M5 12l7-7 7 7" />
            </svg>
            High freezer spend
          </span>
          <span class="aui-chart-pill">Snapshot</span>
        </div>

        <div class="aui-chart-frame">
          <div class="aui-chart-bar">
            <span class="aui-chart-meta tabular-nums">
              {{
                anomalyHover !== null
                  ? formatAnomalyValue(anomalyValues[anomalyHover])
                  : `${anomalyThresholdLabel} threshold`
              }}
            </span>
            <span class="aui-seg-switch">
              <button
                type="button"
                :aria-pressed="anomalyMetric === 'spend'"
                class="aui-seg-btn"
                :class="{ active: anomalyMetric === 'spend' }"
                @click="anomalyMetric = 'spend'"
              >
                Spend
              </button>
              <button
                type="button"
                :aria-pressed="anomalyMetric === 'usage'"
                class="aui-seg-btn"
                :class="{ active: anomalyMetric === 'usage' }"
                @click="anomalyMetric = 'usage'"
              >
                Usage
              </button>
            </span>
          </div>

          <div
            class="aui-chart-stage is-crosshair"
            @pointerdown="anomalyHover = indexFromPointer($event, anomalyValues.length)"
            @pointermove="anomalyHover = indexFromPointer($event, anomalyValues.length)"
            @pointerleave="anomalyHover = null"
            @pointercancel="anomalyHover = null"
          >
            <svg :viewBox="`0 0 ${SVG_W} ${SVG_H}`" preserveAspectRatio="none" class="aui-chart-svg" aria-hidden="true">
              <defs>
                <linearGradient id="anomaly-fill" x1="0" y1="0" x2="0" y2="1">
                  <stop offset="0%" stop-color="#ee5c61" stop-opacity="0.16" />
                  <stop offset="100%" stop-color="#ee5c61" stop-opacity="0" />
                </linearGradient>
              </defs>
              <!-- Subtle grid lines -->
              <line
                v-for="y in anomalyGridYs"
                :key="y"
                x1="0"
                :y1="y"
                :x2="SVG_W"
                :y2="y"
                stroke="var(--aui-line)"
                stroke-width="1"
                opacity="0.7"
              />
              <!-- Threshold line -->
              <line
                x1="0"
                :y1="anomalyY(anomalyThresholdVal)"
                :x2="SVG_W"
                :y2="anomalyY(anomalyThresholdVal)"
                stroke="var(--aui-danger)"
                stroke-width="1"
                stroke-dasharray="4 3"
                opacity="0.55"
              />
              <path :d="anomalyAreaPath" fill="url(#anomaly-fill)" />
              <path
                :d="anomalyPath"
                fill="none"
                stroke="#ee5c61"
                stroke-width="2.25"
                stroke-linecap="round"
                stroke-linejoin="round"
                vector-effect="non-scaling-stroke"
              />
              <circle
                v-if="anomalyHover !== null"
                :cx="anomalyX(anomalyHover, anomalyValues.length)"
                :cy="anomalyY(anomalyValues[anomalyHover])"
                r="4.2"
                fill="#ee5c61"
                stroke="var(--aui-surface)"
                stroke-width="2"
              />
            </svg>

            <template v-if="anomalyHover !== null">
              <span
                class="aui-chart-cursor"
                :style="{ left: `${(anomalyHover / (anomalyValues.length - 1)) * 100}%` }"
              />
              <span
                class="aui-chart-tooltip-anchor"
                :style="{
                  left: `${Math.min(Math.max((anomalyHover / (anomalyValues.length - 1)) * 100, 26), 74)}%`,
                }"
              >
                <div class="aui-chart-tooltip tabular-nums">
                  <span class="aui-tooltip-item">
                    <span class="aui-tooltip-dot" style="background: var(--aui-danger)" />
                    {{ formatAnomalyValue(anomalyValues[anomalyHover]) }}
                  </span>
                </div>
              </span>
            </template>
          </div>
        </div>

        <div class="aui-anomaly-foot">
          <span class="aui-anomaly-total tabular-nums">$2,112 spent</span>
          <code class="font-mono aui-mono-red">+$1,834.66</code>
          <span class="aui-anomaly-sub">vs 3 months</span>
        </div>
      </div>

      <button type="button" class="aui-insight-pill" @click="emit('followUp', PILLS[1])">
        {{ PILLS[1] }}
      </button>
    </div>

    <!-- Page 3: Allocation -->
    <div v-else key="allocation" class="aui-insight-page">
      <p class="aui-insight-prose">
        You’re heavily invested in
        <span class="aui-inline-entity">
          <span class="aui-inline-dot is-warning" />@Vanilla
        </span>
        — it’s <span class="aui-strong">72.5%</span> of your case.
      </p>

      <div class="aui-insight-card">
        <span class="aui-alloc-head">
          <span class="aui-alloc-badge">V</span>
          Vanilla allocation
        </span>
        <span class="aui-alloc-amount tabular-nums">{{ activeSeg.amount }}</span>

        <div class="aui-alloc-bar" role="group" aria-label="Allocation segments">
          <button
            v-for="s in ALLOCATION_SEGMENTS"
            :key="s.name"
            type="button"
            :aria-pressed="selectedSeg === s.name"
            :aria-label="`${s.label}: ${s.pct}%`"
            class="aui-alloc-seg"
            :class="[`bg-${s.tone}`, { selected: selectedSeg === s.name }]"
            :style="{ width: `${s.pct}%` }"
            @click="selectedSeg = s.name"
          >
            <span class="aui-alloc-sheen" :class="{ selected: selectedSeg === s.name }" />
          </button>
        </div>

        <div class="aui-alloc-legend">
          <button
            v-for="s in ALLOCATION_SEGMENTS"
            :key="s.name"
            type="button"
            :aria-pressed="selectedSeg === s.name"
            class="aui-legend-pill"
            :class="{ selected: selectedSeg === s.name }"
            @click="selectedSeg = s.name"
          >
            <span class="aui-legend-dot" :class="`bg-${s.tone}`" />
            <span>{{ s.name }}</span>
            <span class="tabular-nums">{{ s.pct }}%</span>
          </button>
        </div>

        <div class="aui-alloc-note">
          <span class="aui-alloc-note-title" :class="`text-${activeSeg.tone}`">
            {{ activeSeg.label }}
          </span>
          <span class="aui-alloc-note-body">
            Contribution snapshot across current inventory value. Segment selection changes the inspected group without moving the card.
          </span>
        </div>
      </div>

      <button type="button" class="aui-insight-pill" @click="emit('followUp', PILLS[2])">
        {{ PILLS[2] }}
      </button>
    </div>
  </div>
</template>

<style scoped>
.aui-insights {
  min-height: 408px;
  width: 100%;
  max-width: 344px;
}

.aui-insights-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.aui-insights-heading {
  display: inline-flex;
  align-items: baseline;
  gap: 6px;
}

.aui-insights-title {
  font-size: 13px;
  font-weight: 600;
  color: var(--aui-ink);
}

.aui-insights-count {
  font-size: 13px;
  color: var(--aui-ink-3);
}

.aui-insights-nav {
  display: inline-flex;
  align-items: center;
  gap: 2px;
}

.aui-pager-btn {
  display: flex;
  width: 24px;
  height: 24px;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-chip);
  color: var(--aui-ink-3);
  transition: background-color 100ms ease, color 100ms ease, transform 120ms ease;
}

.aui-pager-btn:hover {
  background: var(--aui-hover);
  color: var(--aui-ink);
}

.aui-pager-btn:active {
  transform: scale(0.96);
}

.aui-insight-page {
  animation: aui-fade-in 220ms ease-out both;
}

.aui-insight-prose {
  margin-top: 6px;
  font-size: 12.5px;
  line-height: 1.6;
  color: var(--aui-ink-2);
}

.aui-strong {
  font-weight: 500;
  color: var(--aui-ink);
}

.aui-inline-entity {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  vertical-align: baseline;
  font-weight: 500;
  color: var(--aui-ink);
}

.aui-inline-dot {
  display: inline-block;
  width: 10px;
  height: 10px;
  border-radius: 9999px;
}

.aui-inline-dot.is-warning {
  background: var(--aui-warning);
}

.aui-mono-red {
  font-size: 11.5px;
  color: var(--aui-danger);
}

.aui-mono-green {
  font-size: 11.5px;
  color: var(--aui-success);
}

.aui-insight-card {
  margin-top: 8px;
  min-height: 278px;
  border-radius: var(--aui-radius-card);
  background: var(--aui-surface);
  padding: 12px;
  box-shadow: var(--aui-shadow-hairline);
}

.aui-compare-head {
  display: flex;
  align-items: center;
  gap: 16px;
}

.aui-compare-col {
  flex: 1;
}

.aui-compare-name {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 11.5px;
  color: var(--aui-ink-2);
}

.aui-series-dot {
  width: 8px;
  height: 8px;
  border-radius: 9999px;
}

.aui-compare-val {
  display: block;
  font-size: 17px;
  font-weight: 600;
  letter-spacing: -0.01em;
}

.aui-compare-val.is-red {
  color: var(--aui-danger);
}

.aui-compare-val.is-green {
  color: var(--aui-success);
}

.aui-chart-frame {
  margin-top: 8px;
  overflow: hidden;
  border-radius: var(--aui-radius-control);
  background: var(--aui-inset);
  box-shadow: var(--aui-shadow-hairline);
}

.aui-chart-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  border-bottom: 1px solid var(--aui-line);
  padding: 6px 10px;
}

.aui-chart-meta {
  font-size: 11px;
  color: var(--aui-ink-3);
}

.aui-chart-pill {
  border-radius: var(--aui-radius-pill);
  background: var(--aui-field);
  padding: 2px 8px;
  font-size: 10.5px;
  font-weight: 500;
  color: var(--aui-ink-2);
}

.aui-chart-stage {
  position: relative;
  height: 166px;
  overflow: hidden;
  touch-action: pan-y;
}

.aui-chart-stage.is-crosshair {
  cursor: crosshair;
}

.aui-chart-svg {
  display: block;
  width: 100%;
  height: 100%;
}

.aui-chart-cursor {
  position: absolute;
  z-index: 4;
  top: 0;
  bottom: 0;
  width: 1px;
  background: var(--aui-ink);
  opacity: 0.26;
  pointer-events: none;
}

.aui-chart-tooltip-anchor {
  position: absolute;
  z-index: 5;
  top: 8px;
  transform: translateX(-50%);
  pointer-events: none;
}

.aui-chart-tooltip {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 5px 9px;
  border: 1px solid var(--aui-tooltip-border);
  border-radius: var(--aui-radius-control);
  color: var(--aui-tooltip-fg);
  background: var(--aui-tooltip-bg);
  box-shadow: var(--aui-shadow-overlay);
  font-size: 11.5px;
  white-space: nowrap;
}

.aui-tooltip-item {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.aui-tooltip-dot {
  width: 8px;
  height: 8px;
  flex-shrink: 0;
  border-radius: 9999px;
}

/* Anomaly */
.aui-anomaly-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.aui-anomaly-title {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  font-weight: 500;
  color: var(--aui-ink);
}

.aui-seg-switch {
  display: inline-flex;
  border-radius: var(--aui-radius-pill);
  background: var(--aui-field);
  padding: 2px;
}

.aui-seg-btn {
  border-radius: var(--aui-radius-pill);
  padding: 2px 8px;
  font-size: 10.5px;
  font-weight: 500;
  color: var(--aui-ink-3);
  transition: background-color 150ms ease, color 150ms ease, box-shadow 150ms ease, transform 120ms ease;
}

.aui-seg-btn:hover {
  color: var(--aui-ink-2);
}

.aui-seg-btn.active {
  background: var(--aui-surface);
  color: var(--aui-ink);
  box-shadow: var(--aui-shadow-btn);
}

.aui-seg-btn:active {
  transform: scale(0.96);
}

.aui-anomaly-foot {
  margin-top: 6px;
  display: flex;
  align-items: baseline;
  gap: 8px;
}

.aui-anomaly-total {
  font-size: 17px;
  font-weight: 600;
  letter-spacing: -0.01em;
  color: var(--aui-ink);
}

.aui-anomaly-sub {
  font-size: 11px;
  color: var(--aui-ink-3);
}

/* Allocation */
.aui-alloc-head {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  font-weight: 500;
  color: var(--aui-ink);
}

.aui-alloc-badge {
  display: inline-flex;
  width: 14px;
  height: 14px;
  align-items: center;
  justify-content: center;
  border-radius: 9999px;
  background: var(--aui-warning);
  font-size: 8px;
  font-weight: 700;
  color: #ffffff;
}

.aui-alloc-amount {
  margin-top: 4px;
  display: block;
  font-size: 20px;
  font-weight: 600;
  letter-spacing: -0.01em;
  color: var(--aui-ink);
}

.aui-alloc-bar {
  margin-top: 12px;
  display: flex;
  height: 36px;
  gap: 2px;
  overflow: hidden;
  border-radius: var(--aui-radius-pill);
  background: var(--aui-field);
  padding: 2px;
}

.aui-alloc-seg {
  position: relative;
  height: 100%;
  overflow: hidden;
  border-radius: var(--aui-radius-pill);
  opacity: 0.58;
  transition: opacity 300ms var(--aui-ease-link), transform 200ms ease, box-shadow 300ms ease;
}

.aui-alloc-seg.selected {
  opacity: 1;
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.22);
}

.aui-alloc-seg:active {
  transform: scale(0.98);
}

.aui-alloc-sheen {
  position: absolute;
  top: 4px;
  bottom: 4px;
  left: 4px;
  width: 0;
  opacity: 0;
  border-radius: var(--aui-radius-pill);
  background: rgba(255, 255, 255, 0.2);
  transition: width 500ms var(--aui-ease-link), opacity 500ms var(--aui-ease-link);
}

.aui-alloc-sheen.selected {
  width: calc(100% - 8px);
  opacity: 1;
}

.bg-warning {
  background: var(--aui-warning);
}

.bg-ink2 {
  background: var(--aui-line-strong);
}

.bg-ink3 {
  background: var(--aui-line);
}

.text-warning {
  color: var(--aui-warning);
}

.text-ink2 {
  color: var(--aui-ink-2);
}

.text-ink3 {
  color: var(--aui-ink-3);
}

.aui-alloc-legend {
  margin-top: 8px;
  display: flex;
  align-items: center;
  gap: 6px;
}

.aui-legend-pill {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  border-radius: var(--aui-radius-pill);
  padding: 2px 6px;
  font-size: 11px;
  color: var(--aui-ink-2);
  transition: background-color 150ms ease, color 150ms ease, transform 120ms ease;
}

.aui-legend-pill:hover {
  background: var(--aui-hover);
  color: var(--aui-ink);
}

.aui-legend-pill.selected {
  background: var(--aui-field);
  color: var(--aui-ink);
}

.aui-legend-pill:active {
  transform: scale(0.96);
}

.aui-legend-dot {
  width: 6px;
  height: 6px;
  border-radius: 9999px;
}

.aui-alloc-note {
  margin-top: 12px;
  min-height: 64px;
  border-radius: var(--aui-radius-control);
  background: var(--aui-inset);
  padding: 8px 10px;
  box-shadow: var(--aui-shadow-hairline);
}

.aui-alloc-note-title {
  display: block;
  font-size: 11.5px;
  font-weight: 500;
}

.aui-alloc-note-body {
  margin-top: 4px;
  display: block;
  font-size: 11px;
  line-height: 1.6;
  color: var(--aui-ink-3);
}

.aui-insight-pill {
  margin-top: 8px;
  border-radius: var(--aui-radius-pill);
  background: var(--aui-surface);
  padding: 6px 12px;
  text-align: left;
  font-size: 12px;
  color: var(--aui-ink);
  box-shadow: var(--aui-shadow-btn);
  transition: background-color 100ms ease;
}

.aui-insight-pill:hover {
  background: var(--aui-hover);
}
</style>
