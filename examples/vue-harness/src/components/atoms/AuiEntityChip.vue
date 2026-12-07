<script setup lang="ts">
withDefaults(
  defineProps<{
    name: string;
    color?: string;
    monogram?: string;
  }>(),
  { color: "#e08a3c" },
);
</script>

<template>
  <span class="aui-entity-chip">
    <span class="aui-monogram" :style="{ background: color }">
      {{ monogram ?? name.charAt(0).toUpperCase() }}
    </span>
    <span class="aui-entity-name">{{ name }}</span>
  </span>
</template>

<style scoped>
.aui-entity-chip {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  margin: 0 2px;
  border-radius: var(--aui-radius-pill);
  background: var(--aui-field);
  padding: 1px 6px 1px 3px;
  vertical-align: middle;
  box-shadow: var(--aui-shadow-hairline);
}

.aui-monogram {
  display: inline-flex;
  width: 16px;
  height: 16px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-pill);
  font-size: 9px;
  font-weight: 600;
  line-height: 1;
  color: #ffffff;
}

.aui-entity-name {
  font-size: 12px;
  font-weight: 500;
  color: var(--aui-ink);
}
</style>
