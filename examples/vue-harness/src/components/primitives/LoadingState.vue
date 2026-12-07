<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";

export type LoadingVariant = "Drive" | "Dots" | "Orbit" | "Surfer";

const props = withDefaults(
  defineProps<{
    label?: string;
    variant?: LoadingVariant;
  }>(),
  {
    variant: "Drive",
  },
);

const chevron = Array.from({ length: 9 }, (_, i) => {
  const r = Math.floor(i / 3);
  const c = i % 3;
  return (c + Math.abs(r - 1)) * 90;
});

const ORBIT_ORDER = [0, 1, 2, 5, 8, 7, 6, 3];
const orbit = Array.from({ length: 9 }, (_, i) => {
  const k = ORBIT_ORDER.indexOf(i);
  return k === -1 ? null : k * 110;
});

const PATTERNS: Record<
  "Drive" | "Dots" | "Orbit",
  { delays: (number | null)[]; dur: number; round: boolean }
> = {
  Drive: { delays: chevron, dur: 650, round: false },
  Dots: { delays: chevron, dur: 650, round: true },
  Orbit: { delays: orbit, dur: 950, round: false },
};

const ds = ref(0);
let timer: ReturnType<typeof setInterval> | null = null;

onMounted(() => {
  timer = setInterval(() => {
    ds.value += 1;
  }, 100);
});

onUnmounted(() => {
  if (timer) clearInterval(timer);
});

const elapsed = computed(() => {
  const total = ds.value / 10;
  if (total < 60) return `${total.toFixed(1)}s`;
  return `${Math.floor(total / 60)}m ${(total % 60).toFixed(1)}s`;
});

const isSurfer = computed(() => props.variant === "Surfer");
const resolvedLabel = computed(
  () => props.label ?? (isSurfer.value ? "Subway surfing" : "Churning"),
);
const pattern = computed(() =>
  isSurfer.value ? PATTERNS.Drive : PATTERNS[props.variant as "Drive" | "Dots" | "Orbit"] ?? PATTERNS.Drive,
);

const surferScore = computed(() => String(1040 + ds.value * 17).padStart(6, "0"));
const surferCoins = computed(() => 24 + Math.floor(ds.value / 3));
</script>

<template>
  <div v-if="isSurfer" role="status" class="aui-surfer-wrap">
    <div class="aui-loading-row">
      <span aria-hidden="true" class="aui-pixel-grid">
        <span
          v-for="(delay, idx) in pattern.delays"
          :key="idx"
          class="aui-pixel-cell"
          :style="{
            opacity: delay === null ? 0.07 : 0.15,
            animation: delay === null ? 'none' : `aui-pixel-on ${pattern.dur}ms ease-in-out ${delay}ms infinite`,
          }"
        />
      </span>
      <span class="aui-shimmer aui-loading-label">{{ resolvedLabel }}</span>
      <span class="font-mono tabular-nums aui-loading-elapsed">{{ elapsed }}</span>
    </div>

    <!-- Animated retro 3-lane subway runner card (zero external network dependency) -->
    <div class="aui-surfer-card" aria-label="Retro subway runner animation">
      <div class="aui-surfer-stage">
        <svg viewBox="0 0 320 180" class="aui-surfer-svg" aria-hidden="true">
          <defs>
            <linearGradient id="surfer-sky" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stop-color="#192138" />
              <stop offset="52%" stop-color="#394473" />
              <stop offset="100%" stop-color="#f28c5c" />
            </linearGradient>
            <linearGradient id="surfer-track" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stop-color="#222531" />
              <stop offset="100%" stop-color="#14161e" />
            </linearGradient>
            <linearGradient id="train-red" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stop-color="#ef625b" />
              <stop offset="100%" stop-color="#b5332d" />
            </linearGradient>
            <linearGradient id="train-blue" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stop-color="#4e9eff" />
              <stop offset="100%" stop-color="#225db5" />
            </linearGradient>
          </defs>

          <!-- Sky & horizon glow -->
          <rect width="320" height="72" fill="url(#surfer-sky)" />
          <circle cx="160" cy="64" r="18" fill="#ffd28a" opacity="0.88" />
          <!-- City skyline silhouettes -->
          <path
            d="M0 72V44h18v10h14V36h22v18h12V48h20v24M228 72V46h20v8h16V34h24v20h14V44h18v28z"
            fill="#1f253c"
            opacity="0.85"
          />

          <!-- Track bed -->
          <polygon points="0,72 320,72 320,180 0,180" fill="url(#surfer-track)" />

          <!-- 3 perspective lanes -->
          <g stroke="rgba(255,255,255,0.16)" stroke-width="1.4">
            <line x1="126" y1="72" x2="10" y2="180" />
            <line x1="148" y1="72" x2="112" y2="180" />
            <line x1="172" y1="72" x2="208" y2="180" />
            <line x1="194" y1="72" x2="310" y2="180" />
          </g>

          <!-- Animated track sleepers -->
          <g class="surfer-ties" stroke="rgba(255,255,255,0.12)" stroke-width="2">
            <line x1="112" y1="84" x2="208" y2="84" />
            <line x1="92" y1="100" x2="228" y2="100" />
            <line x1="68" y1="120" x2="252" y2="120" />
            <line x1="40" y1="145" x2="280" y2="145" />
            <line x1="12" y1="172" x2="308" y2="172" />
          </g>

          <!-- Oncoming left train car -->
          <g class="surfer-train-left">
            <rect x="64" y="82" width="44" height="36" rx="5" fill="url(#train-red)" />
            <rect x="70" y="88" width="32" height="12" rx="2" fill="#ffd9c4" opacity="0.85" />
            <circle cx="72" cy="109" r="3" fill="#fff2a6" />
            <circle cx="100" cy="109" r="3" fill="#fff2a6" />
          </g>

          <!-- Oncoming right train car -->
          <g class="surfer-train-right">
            <rect x="212" y="92" width="46" height="38" rx="5" fill="url(#train-blue)" />
            <rect x="218" y="98" width="34" height="12" rx="2" fill="#d3ebff" opacity="0.85" />
            <circle cx="221" cy="120" r="3" fill="#fff2a6" />
            <circle cx="249" cy="120" r="3" fill="#fff2a6" />
          </g>

          <!-- Center gold coins streaming toward player -->
          <g class="surfer-coins">
            <circle cx="160" cy="92" r="3.5" fill="#f7c948" stroke="#fff3c4" stroke-width="1" />
            <circle cx="160" cy="112" r="4.5" fill="#f7c948" stroke="#fff3c4" stroke-width="1" />
            <circle cx="160" cy="135" r="5.5" fill="#f7c948" stroke="#fff3c4" stroke-width="1" />
          </g>

          <!-- Runner sprite (bobs + weaves cleanly across lanes) -->
          <g class="surfer-runner">
            <ellipse cx="160" cy="166" rx="14" ry="4" fill="rgba(0,0,0,0.45)" />
            <!-- Hoverboard -->
            <rect x="148" y="156" width="24" height="6" rx="3" fill="#38bdf8" />
            <!-- Body / hoodie -->
            <rect x="152" y="135" width="16" height="20" rx="5" fill="#f97316" />
            <!-- Cap + head -->
            <circle cx="160" cy="127" r="7" fill="#fde68a" />
            <path d="M153 125c1-5 13-5 14 0h3v3h-17z" fill="#ef4444" />
          </g>
        </svg>

        <!-- Minimal HUD overlay -->
        <div class="aui-surfer-hud font-mono tabular-nums">
          <span class="aui-surfer-pill">{{ surferScore }}</span>
          <span class="aui-surfer-coin">● {{ surferCoins }}</span>
        </div>
      </div>
    </div>
  </div>

  <div v-else role="status" class="aui-loading-row">
    <span aria-hidden="true" class="aui-pixel-grid">
      <span
        v-for="(delay, idx) in pattern.delays"
        :key="idx"
        class="aui-pixel-cell"
        :class="{ round: pattern.round }"
        :style="{
          opacity: delay === null ? 0.07 : 0.15,
          animation: delay === null ? 'none' : `aui-pixel-on ${pattern.dur}ms ease-in-out ${delay}ms infinite`,
        }"
      />
    </span>
    <span class="aui-shimmer aui-loading-label">{{ resolvedLabel }}</span>
    <span class="font-mono tabular-nums aui-loading-elapsed">{{ elapsed }}</span>
  </div>
</template>

<style scoped>
.aui-surfer-wrap {
  display: flex;
  width: fit-content;
  flex-direction: column;
  align-items: flex-start;
}

.aui-loading-row {
  display: inline-flex;
  align-items: center;
  gap: 10px;
}

.aui-pixel-grid {
  display: grid;
  flex-shrink: 0;
  grid-template-columns: repeat(3, 4px);
  gap: 1.5px;
}

.aui-pixel-cell {
  width: 4px;
  height: 4px;
  border-radius: 1px;
  background: var(--aui-ink);
}

.aui-pixel-cell.round {
  border-radius: 9999px;
}

.aui-loading-label {
  font-size: 13px;
  font-weight: 500;
}

.aui-loading-elapsed {
  font-size: 12px;
  color: var(--aui-ink-3);
}

.aui-surfer-card {
  margin-top: 8px;
  width: 224px;
  overflow: hidden;
  border-radius: var(--aui-radius-card);
  box-shadow: var(--aui-shadow-overlay);
  animation: aui-pop-in 200ms var(--aui-ease-link) both;
  transform-origin: top left;
}

.aui-surfer-stage {
  position: relative;
  aspect-ratio: 16 / 9;
  width: 100%;
  background: var(--aui-tooltip-bg);
  overflow: hidden;
}

.aui-surfer-svg {
  display: block;
  width: 100%;
  height: 100%;
}

.aui-surfer-hud {
  position: absolute;
  top: 6px;
  left: 6px;
  right: 6px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  pointer-events: none;
  font-size: 9.5px;
  font-weight: 500;
}

.aui-surfer-pill {
  border-radius: 999px;
  background: rgba(15, 18, 28, 0.72);
  color: #f8fafc;
  padding: 2px 6px;
  letter-spacing: 0.04em;
}

.aui-surfer-coin {
  border-radius: 999px;
  background: rgba(15, 18, 28, 0.72);
  color: #f7c948;
  padding: 2px 6px;
}

.surfer-ties {
  animation: surfer-ties-scroll 450ms linear infinite;
}

.surfer-train-left {
  transform-origin: 126px 72px;
  animation: surfer-approach 1.9s ease-in infinite;
}

.surfer-train-right {
  transform-origin: 194px 72px;
  animation: surfer-approach 2.3s ease-in -1.1s infinite;
}

.surfer-coins {
  animation: surfer-coins-pulse 700ms ease-in-out infinite;
}

.surfer-runner {
  animation: surfer-weave 2.6s ease-in-out infinite;
}

@keyframes surfer-ties-scroll {
  from {
    transform: translateY(-6px);
  }
  to {
    transform: translateY(10px);
  }
}

@keyframes surfer-approach {
  0% {
    opacity: 0;
    transform: scale(0.32) translateY(-16px);
  }
  20% {
    opacity: 1;
  }
  85% {
    opacity: 1;
  }
  100% {
    opacity: 0;
    transform: scale(1.22) translateY(34px);
  }
}

@keyframes surfer-coins-pulse {
  0%,
  100% {
    transform: translateY(0px);
  }
  50% {
    transform: translateY(5px);
  }
}

@keyframes surfer-weave {
  0%,
  100% {
    transform: translate(0px, 0px);
  }
  25% {
    transform: translate(18px, -4px);
  }
  50% {
    transform: translate(0px, -2px);
  }
  75% {
    transform: translate(-18px, -5px);
  }
}
</style>
