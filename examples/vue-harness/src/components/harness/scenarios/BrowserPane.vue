<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import AgentScreen from "../../primitives/AgentScreen.vue";

const variant = ref<"Loading" | "Working">("Loading");
let timer: ReturnType<typeof setTimeout> | null = null;

onMounted(() => {
  timer = setTimeout(() => {
    variant.value = "Working";
  }, 2400);
});

onUnmounted(() => {
  if (timer) clearTimeout(timer);
});
</script>

<template>
  <AgentScreen agent-name="Browser agent" :variant="variant" />
</template>
