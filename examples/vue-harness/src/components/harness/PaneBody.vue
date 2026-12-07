<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import LoadingState from "../primitives/LoadingState.vue";

const props = defineProps<{
  beat: number;
}>();

const show = ref(false);
let timer: ReturnType<typeof setTimeout> | null = null;

onMounted(() => {
  timer = setTimeout(() => {
    show.value = true;
  }, props.beat);
});

onUnmounted(() => {
  if (timer) clearTimeout(timer);
});
</script>

<template>
  <div v-if="!show" class="aui-pane-loading">
    <LoadingState label="Gathering" variant="Dots" />
  </div>
  <div v-else class="aui-pane-ready">
    <slot />
  </div>
</template>

<style scoped>
.aui-pane-loading {
  display: flex;
  height: 100%;
  align-items: center;
  justify-content: center;
  padding-bottom: 40px;
}

.aui-pane-ready {
  animation: aui-fade-up 400ms var(--aui-ease-out-strong) both;
}
</style>
