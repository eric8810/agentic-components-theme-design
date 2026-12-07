<script setup lang="ts">
import { ref } from "vue";
import InsightCards from "../../primitives/InsightCards.vue";
import StreamingText from "../../primitives/StreamingText.vue";

const emit = defineEmits<{
  followUp: [text: string];
}>();

const showCards = ref(false);
</script>

<template>
  <div>
    <div class="aui-workload-prose">
      <StreamingText
        fill
        :loop="false"
        @done="showCards = true"
        @follow-up="(text) => emit('followUp', text)"
      />
    </div>
    <div v-if="showCards" class="aui-workload-cards">
      <InsightCards @follow-up="(text) => emit('followUp', text)" />
    </div>
  </div>
</template>

<style scoped>
.aui-workload-prose {
  max-width: 630px;
}

.aui-workload-cards {
  margin-top: 20px;
  animation: aui-fade-up 450ms var(--aui-ease-out-strong) both;
}
</style>
