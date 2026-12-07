<script setup lang="ts">
import { nextTick, ref, watch } from "vue";
import { useGlideHighlight } from "../../composables/useGlideHighlight";

const props = withDefaults(
  defineProps<{
    rowSelector?: string;
    radius?: "chip" | "control" | "nav";
    strong?: boolean;
    gap?: string;
    activeIndex?: number | null;
  }>(),
  {
    rowSelector: "[data-menu-row]",
    radius: "control",
    strong: false,
    gap: "2px",
    activeIndex: null,
  },
);

const containerRef = ref<HTMLElement | null>(null);
const { box, visible, moveTo, moveToIndex, hide, onBlurCapture } = useGlideHighlight(
  containerRef,
  props.rowSelector,
);

watch(
  () => props.activeIndex,
  async (idx) => {
    await nextTick();
    if (idx === null || idx === undefined || idx < 0) {
      hide();
    } else {
      moveToIndex(idx);
    }
  },
  { immediate: true },
);

defineExpose({ hide });
</script>

<template>
  <div
    ref="containerRef"
    class="aui-glide-menu"
    :class="{ 'is-gliding': visible }"
    :style="{ gap }"
    @mouseover="moveTo($event.target)"
    @mouseleave="activeIndex !== null && activeIndex >= 0 ? moveToIndex(activeIndex) : hide()"
    @focusin="moveTo($event.target)"
    @focusout="onBlurCapture"
  >
    <span
      aria-hidden="true"
      class="aui-glide-pill"
      :class="[`r-${radius}`, { 'is-strong': strong }]"
      :style="{
        top: `${box?.top ?? 0}px`,
        left: `${box?.left ?? 0}px`,
        width: `${box?.width ?? 0}px`,
        height: `${box?.height ?? 0}px`,
        opacity: box && visible ? 1 : 0,
      }"
    />
    <slot />
  </div>
</template>

<style scoped>
.aui-glide-menu {
  position: relative;
  display: flex;
  flex-direction: column;
}

.aui-glide-pill {
  position: absolute;
  pointer-events: none;
  background: var(--aui-hover);
  transition:
    top 220ms var(--aui-ease-out-strong),
    left 220ms var(--aui-ease-out-strong),
    width 220ms var(--aui-ease-out-strong),
    height 220ms var(--aui-ease-out-strong),
    opacity 150ms ease;
}

.aui-glide-pill.is-strong {
  background: var(--aui-hover-strong);
}

.aui-glide-pill.r-chip {
  border-radius: var(--aui-radius-chip);
}

.aui-glide-pill.r-nav {
  border-radius: 7px;
}

.aui-glide-pill.r-control {
  border-radius: var(--aui-radius-control);
}
</style>
