<script setup lang="ts">
import { ref } from "vue";
import ThinkingState from "../../primitives/ThinkingState.vue";
import StreamLine from "../StreamLine.vue";

const settled = ref(false);
</script>

<template>
  <div>
    <ThinkingState variant="Search" @settled="settled = true" />
    <div v-if="settled" class="aui-find-done">
      <StreamLine
        tone="ink-2"
        text="Found it — the flavor page redesign ticket, plus the two docs it references. The retrieved chunks are in the side panel."
      />
    </div>
  </div>
</template>

<style scoped>
.aui-find-done {
  margin-top: 4px;
  animation: aui-fade-in 200ms ease-out both;
}
</style>
