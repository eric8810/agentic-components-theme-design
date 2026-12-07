<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import { TAG_COLORS } from "../../data/suppliers";

const props = defineProps<{
  tags: string[];
}>();

const containerRef = ref<HTMLElement | null>(null);
const measureRef = ref<HTMLElement | null>(null);
const visibleCount = ref(props.tags.length);

let observer: ResizeObserver | null = null;

function updateLayout() {
  const container = containerRef.value;
  const measure = measureRef.value;
  if (!container || !measure) return;

  const available = container.clientWidth;
  if (available <= 0) return;

  const tagEls = Array.from(measure.querySelectorAll<HTMLElement>("[data-tag-measure]"));
  const moreEl = measure.querySelector<HTMLElement>("[data-more-measure]");
  const moreWidth = moreEl?.offsetWidth ?? 0;

  let used = 0;
  let count = 0;

  for (let i = 0; i < tagEls.length; i += 1) {
    const nextUsed = used + (count > 0 ? 4 : 0) + tagEls[i].offsetWidth;
    const hiddenAfter = props.tags.length - (i + 1);
    const totalWithOverflow = nextUsed + (hiddenAfter > 0 ? 4 + moreWidth : 0);
    if (totalWithOverflow > available) break;
    used = nextUsed;
    count += 1;
  }

  visibleCount.value = count;
}

onMounted(() => {
  updateLayout();
  if (containerRef.value) {
    observer = new ResizeObserver(updateLayout);
    observer.observe(containerRef.value);
  }
});

onUnmounted(() => {
  observer?.disconnect();
});

watch(
  () => props.tags,
  async () => {
    await nextTick();
    updateLayout();
  },
);

const visibleTags = computed(() => props.tags.slice(0, visibleCount.value));
const hiddenCount = computed(() => props.tags.length - visibleCount.value);

function tagBase(name: string): string {
  return TAG_COLORS[name] ?? "var(--aui-ink-3)";
}
</script>

<template>
  <div
    ref="containerRef"
    class="records-tags"
    :title="tags.join(', ')"
    :aria-label="`Categories: ${tags.join(', ')}`"
  >
    <div ref="measureRef" class="records-tags-measure" aria-hidden="true">
      <span v-for="tag in tags" :key="`m-${tag}`" data-tag-measure>
        <span class="records-tag" :style="{ '--tag-base': tagBase(tag) }">{{ tag }}</span>
      </span>
      <span data-more-measure class="records-more-tag">+{{ tags.length }}</span>
    </div>

    <span
      v-for="tag in visibleTags"
      :key="tag"
      class="records-tag"
      :style="{ '--tag-base': tagBase(tag) }"
    >
      {{ tag }}
    </span>
    <span v-if="hiddenCount > 0" class="records-more-tag">+{{ hiddenCount }}</span>
  </div>
</template>

<style scoped>
.records-tags {
  position: relative;
  display: flex;
  width: 100%;
  min-width: 0;
  align-items: center;
  gap: 4px;
  overflow: hidden;
}

.records-tags-measure {
  position: absolute;
  top: 0;
  left: 0;
  display: flex;
  width: max-content;
  gap: 4px;
  pointer-events: none;
  visibility: hidden;
}

.records-tags-measure > span {
  display: inline-flex;
}

.records-tag {
  display: inline-flex;
  height: 23px;
  max-width: 115px;
  align-items: center;
  flex-shrink: 0;
  overflow: hidden;
  border: 1px solid color-mix(in srgb, var(--tag-base) 32%, var(--aui-surface));
  border-radius: 8px;
  padding: 0 7px;
  color: color-mix(in srgb, var(--tag-base) 92%, var(--aui-ink));
  background: color-mix(in srgb, var(--tag-base) 18%, var(--aui-surface));
  font-size: 12.5px;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

:global(.dark) .records-tag {
  color: color-mix(in srgb, var(--tag-base) 86%, white);
  background: color-mix(in srgb, var(--tag-base) 34%, var(--aui-surface));
  border-color: color-mix(in srgb, var(--tag-base) 34%, var(--aui-surface));
}

.records-more-tag {
  display: inline-flex;
  height: 23px;
  align-items: center;
  flex-shrink: 0;
  border: 1px solid var(--aui-line-strong);
  border-radius: 6px;
  padding: 0 7px;
  color: var(--aui-ink-3);
  background: var(--aui-inset);
  font-size: 11px;
  font-weight: 500;
}
</style>
