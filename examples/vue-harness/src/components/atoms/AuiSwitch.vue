<script setup lang="ts">
const props = defineProps<{
  modelValue: boolean;
  label?: string;
}>();

const emit = defineEmits<{
  "update:modelValue": [value: boolean];
}>();
</script>

<template>
  <button
    type="button"
    role="switch"
    :aria-checked="props.modelValue"
    :aria-label="label"
    class="aui-switch"
    :class="{ on: props.modelValue }"
    @click="emit('update:modelValue', !props.modelValue)"
  >
    <span class="aui-switch-thumb" />
  </button>
</template>

<style scoped>
.aui-switch {
  position: relative;
  width: 30px;
  height: 18px;
  flex-shrink: 0;
  border-radius: var(--aui-radius-pill);
  background: var(--aui-line-strong);
  transition: background-color 150ms ease;
}

.aui-switch.on {
  background: var(--aui-accent);
}

.aui-switch-thumb {
  position: absolute;
  top: 2px;
  left: 2px;
  width: 14px;
  height: 14px;
  border-radius: var(--aui-radius-pill);
  background: #ffffff;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.22);
  transition: transform 150ms var(--aui-ease-out-strong);
}

.aui-switch.on .aui-switch-thumb {
  transform: translateX(12px);
}
</style>
