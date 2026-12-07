<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import { SCENARIOS, type ScenarioId } from "../../data/scenarios";
import DiffTable from "../primitives/DiffTable.vue";
import LoadingState from "../primitives/LoadingState.vue";
import RecommendationCard from "../primitives/RecommendationCard.vue";
import SelectionActions from "../primitives/SelectionActions.vue";
import ToolChips from "../primitives/ToolChips.vue";
import ReplyBlock from "./ReplyBlock.vue";
import StreamLine from "./StreamLine.vue";
import FindTicketAnswer from "./scenarios/FindTicketAnswer.vue";
import OffboardingAnswer from "./scenarios/OffboardingAnswer.vue";
import ParkingAppealAnswer from "./scenarios/ParkingAppealAnswer.vue";
import WorkloadAnswer from "./scenarios/WorkloadAnswer.vue";

const props = defineProps<{
  scenarioId: ScenarioId;
}>();

const emit = defineEmits<{
  followUp: [text: string];
}>();

const scenario = computed(() => SCENARIOS[props.scenarioId]);
const answered = ref(false);
let timer: ReturnType<typeof setTimeout> | null = null;

onMounted(() => {
  timer = setTimeout(() => {
    answered.value = true;
  }, scenario.value.beat);
});

onUnmounted(() => {
  if (timer) clearTimeout(timer);
});
</script>

<template>
  <article class="aui-asst-article">
    <div v-if="answered" class="aui-asst-answer">
      <ParkingAppealAnswer v-if="scenarioId === 'appeal'" />

      <ReplyBlock
        v-else-if="scenarioId === 'todos'"
        intro="Three things are time-sensitive. I put the checklist in the side panel, ordered by how soon they’ll bite — and there’s one call worth making first."
      >
        <RecommendationCard />
      </ReplyBlock>

      <WorkloadAnswer
        v-else-if="scenarioId === 'workload'"
        @follow-up="(text) => emit('followUp', text)"
      />

      <OffboardingAnswer v-else-if="scenarioId === 'offboarding'" />

      <FindTicketAnswer v-else-if="scenarioId === 'find-ticket'" />

      <StreamLine
        v-else-if="scenarioId === 'suppliers'"
        tone="ink-2"
        text="The grid’s on the left. Ask me to filter, enrich, or add a column — I’ll update the table live and show my work here."
      />

      <ReplyBlock
        v-else-if="scenarioId === 'restock'"
        intro="I planned it out and staged the edits. Hover a file chip to preview its diff — nothing runs until you say so."
      >
        <ToolChips />
      </ReplyBlock>

      <ReplyBlock
        v-else-if="scenarioId === 'edits'"
        intro="I staged the changes as a reviewable draft — nothing is applied yet. Sweep through and approve what looks right."
      >
        <DiffTable />
      </ReplyBlock>

      <ReplyBlock
        v-else-if="scenarioId === 'rewrite'"
        intro="Select any passage and hand it to me. I highlighted a line below — pick an action or describe the edit."
      >
        <SelectionActions />
      </ReplyBlock>

      <ReplyBlock
        v-else-if="scenarioId === 'surfer'"
        intro="All done. Thanks for locking in with me."
      />
    </div>

    <div v-else class="aui-asst-loading">
      <LoadingState v-if="scenario.loadingVariant === 'Surfer'" variant="Surfer" />
      <LoadingState v-else label="Thinking" variant="Dots" />
    </div>
  </article>
</template>

<style scoped>
.aui-asst-article {
  min-width: 0;
  animation: aui-fade-up 450ms var(--aui-ease-out-strong) both;
}

.aui-asst-answer {
  animation: aui-fade-in 260ms ease both;
}

.aui-asst-loading {
  display: flex;
  min-height: 24px;
  align-items: center;
  animation: aui-fade-in 200ms ease-out both;
}
</style>
