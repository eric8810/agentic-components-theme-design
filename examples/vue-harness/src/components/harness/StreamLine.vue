<script setup lang="ts">
import { computed, onUnmounted, ref, watch } from "vue";

const props = withDefaults(
  defineProps<{
    text: string;
    tone?: "ink" | "ink-2";
  }>(),
  {
    tone: "ink",
  },
);

const emit = defineEmits<{
  done: [];
}>();

const words = computed(() => props.text.split(" "));
const n = ref(0);
let timer: ReturnType<typeof setTimeout> | null = null;
let doneEmitted = false;

const streaming = computed(() => n.value < words.value.length);
const visibleWords = computed(() => words.value.slice(0, n.value));

function step() {
  if (n.value >= words.value.length) {
    if (!doneEmitted) {
      doneEmitted = true;
      emit("done");
    }
    return;
  }
  timer = setTimeout(() => {
    n.value += 1;
    step();
  }, 34);
}

watch(
  () => props.text,
  () => {
    if (timer) clearTimeout(timer);
    doneEmitted = false;
    n.value = 0;
    step();
  },
  { immediate: true },
);

onUnmounted(() => {
  if (timer) clearTimeout(timer);
});
</script>

<template>
  <p class="aui-stream-line" :class="`tone-${tone}`">
    <span v-for="(word, i) in visibleWords" :key="i" class="inline">{{ `${word} ` }}</span><span
      v-if="streaming"
      class="aui-stream-caret is-streaming"
      aria-hidden="true"
    />
  </p>
</template>

<style scoped>
.aui-stream-line {
  max-width: 620px;
  font-size: 13.5px;
  line-height: 1.65;
}

.aui-stream-line.tone-ink {
  color: var(--aui-ink);
}

.aui-stream-line.tone-ink-2 {
  color: var(--aui-ink-2);
}

.inline {
  display: inline;
}
</style>
