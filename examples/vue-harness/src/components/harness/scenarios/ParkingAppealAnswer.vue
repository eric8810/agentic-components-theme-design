<script setup lang="ts">
import { onUnmounted, ref, watch } from "vue";
import LoadingState from "../../primitives/LoadingState.vue";
import ThinkingState, { type ThinkingRow } from "../../primitives/ThinkingState.vue";
import StreamLine from "../StreamLine.vue";

const stage = ref<"boot" | "think" | "working" | "done">("boot");
let timer: ReturnType<typeof setTimeout> | null = null;

const APPEAL_ROWS: ThinkingRow[] = [
  { primary: "Opening the city parking portal" },
  { primary: "Locating citation #A4471902" },
  { primary: "Filling out the appeal form" },
  { primary: "Attaching evidence", secondary: "2 photos · permit" },
];

watch(stage, (next) => {
  if (timer) {
    clearTimeout(timer);
    timer = null;
  }
  if (next === "working") {
    timer = setTimeout(() => {
      stage.value = "done";
    }, 1800);
  }
});

onUnmounted(() => {
  if (timer) clearTimeout(timer);
});
</script>

<template>
  <div>
    <StreamLine
      tone="ink-2"
      text="Spinning up a browser — you can watch it work in the panel on the right, or click in to take a look."
      @done="stage === 'boot' && (stage = 'think')"
    />

    <div v-if="stage !== 'boot'" class="aui-step-block">
      <ThinkingState
        variant="Steps"
        active="Working the appeal"
        done="Filed the appeal"
        :rows="APPEAL_ROWS"
        @settled="stage === 'think' && (stage = 'working')"
      >
        <template #icon>
          <svg
            width="16"
            height="16"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.9"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
          >
            <circle cx="12" cy="12" r="9" />
            <path d="M3 12h18M12 3a15 15 0 0 1 0 18M12 3a15 15 0 0 0 0 18" />
          </svg>
        </template>
      </ThinkingState>
    </div>

    <div v-if="stage === 'working'" class="aui-loading-block">
      <LoadingState label="Submitting the appeal" variant="Dots" />
    </div>

    <div v-if="stage === 'done'" class="aui-step-block">
      <StreamLine
        text="Done — the appeal for citation #A4471902 is submitted. The city portal returned confirmation PA-6621 and it's now under review; you'll hear back within 14 days. I attached the two curb-sign photos and your resident permit as evidence."
      />
    </div>
  </div>
</template>

<style scoped>
.aui-step-block {
  margin-top: 16px;
  animation: aui-fade-up 400ms var(--aui-ease-out-strong) both;
}

.aui-loading-block {
  margin-top: 16px;
  display: flex;
  min-height: 24px;
  align-items: center;
  animation: aui-fade-in 200ms ease-out both;
}
</style>
