<script setup lang="ts">
import { computed, onUnmounted, ref, watch } from "vue";

const props = withDefaults(
  defineProps<{
    text: string;
    charsPerTick?: number;
    tickMs?: number;
    blurTail?: number;
    caret?: boolean;
  }>(),
  {
    charsPerTick: 2,
    tickMs: 9,
    blurTail: 6,
    caret: true,
  },
);

const emit = defineEmits<{
  progress: [];
  done: [];
}>();

const count = ref(0);
let timer: ReturnType<typeof setInterval> | null = null;

function startStream() {
  if (timer) clearInterval(timer);
  count.value = 0;
  let i = 0;
  timer = setInterval(() => {
    i = Math.min(i + props.charsPerTick, props.text.length);
    count.value = i;
    emit("progress");
    if (i >= props.text.length) {
      if (timer) clearInterval(timer);
      timer = null;
      emit("done");
    }
  }, props.tickMs);
}

watch(
  () => [props.text, props.charsPerTick, props.tickMs],
  () => startStream(),
  { immediate: true },
);

onUnmounted(() => {
  if (timer) clearInterval(timer);
});

const streaming = computed(() => count.value < props.text.length);
const shown = computed(() => props.text.slice(0, count.value));
const split = computed(() =>
  streaming.value ? Math.max(0, shown.value.length - props.blurTail) : shown.value.length,
);
</script>

<template>
  <span>
    {{ shown.slice(0, split) }}<span v-if="split < shown.length" class="aui-stream-tail">{{ shown.slice(split) }}</span><span
      v-if="caret"
      aria-hidden="true"
      class="aui-stream-caret"
      :class="{ 'is-streaming': streaming }"
    />
  </span>
</template>
