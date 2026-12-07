<script setup lang="ts">
import { onUnmounted, ref, watch } from "vue";
import ApprovalCard from "../../primitives/ApprovalCard.vue";
import LoadingState from "../../primitives/LoadingState.vue";
import ReplyBlock from "../ReplyBlock.vue";
import StreamLine from "../StreamLine.vue";

const stage = ref<"form" | "thinking" | "done">("form");
let timer: ReturnType<typeof setTimeout> | null = null;

watch(stage, (next) => {
  if (timer) {
    clearTimeout(timer);
    timer = null;
  }
  if (next === "thinking") {
    timer = setTimeout(() => {
      stage.value = "done";
    }, 1100);
  }
});

onUnmounted(() => {
  if (timer) clearTimeout(timer);
});
</script>

<template>
  <div>
    <ReplyBlock
      intro="Before I archive the vendor, confirm a few details. Single questions advance on their own; multi-selects wait for the arrow."
    >
      <ApprovalCard :resettable="false" @submitted="stage = 'thinking'" />
    </ReplyBlock>

    <div v-if="stage === 'thinking'" class="aui-off-loading">
      <LoadingState label="Archiving vendor" variant="Dots" />
    </div>

    <div v-if="stage === 'done'" class="aui-off-done">
      <StreamLine
        text="Done — I archived Fjord Dairy, moved its 3 open orders to Northwind Creamery, and flagged the cold-chain certificate for renewal. Nothing else in the workflow references the vendor."
      />
    </div>
  </div>
</template>

<style scoped>
.aui-off-loading {
  margin-top: 16px;
  display: flex;
  min-height: 24px;
  align-items: center;
  animation: aui-fade-in 200ms ease-out both;
}

.aui-off-done {
  margin-top: 16px;
  animation: aui-fade-up 400ms var(--aui-ease-out-strong) both;
}
</style>
