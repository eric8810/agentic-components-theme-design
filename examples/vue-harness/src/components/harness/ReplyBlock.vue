<script setup lang="ts">
import { ref } from "vue";
import StreamLine from "./StreamLine.vue";

defineProps<{
  intro: string;
}>();

const ready = ref(false);
</script>

<template>
  <div>
    <StreamLine :text="intro" tone="ink-2" @done="ready = true" />
    <div v-if="ready && $slots.default" class="aui-reply-artifact">
      <slot />
    </div>
  </div>
</template>

<style scoped>
.aui-reply-artifact {
  margin-top: 20px;
  animation: aui-fade-up 400ms var(--aui-ease-out-strong) both;
}
</style>
