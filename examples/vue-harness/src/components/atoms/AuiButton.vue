<script setup lang="ts">
export type ButtonVariant =
  | "primary"
  | "secondary"
  | "ghost"
  | "accent"
  | "success"
  | "quiet";
export type ButtonSize = "xs" | "sm" | "md";

withDefaults(
  defineProps<{
    variant?: ButtonVariant;
    size?: ButtonSize;
    disabled?: boolean;
    type?: "button" | "submit" | "reset";
  }>(),
  {
    variant: "secondary",
    size: "md",
    disabled: false,
    type: "button",
  },
);
</script>

<template>
  <button
    :type="type"
    :disabled="disabled"
    class="aui-btn"
    :class="[`is-${variant}`, `size-${size}`]"
  >
    <slot />
  </button>
</template>

<style scoped>
.aui-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: var(--aui-radius-pill);
  font-weight: 500;
  line-height: 1;
  user-select: none;
  white-space: nowrap;
  transition:
    transform 150ms ease-out,
    background-color 150ms ease-out,
    opacity 150ms ease-out,
    filter 150ms ease-out;
}

.aui-btn:active:not(:disabled) {
  transform: scale(0.96);
}

.aui-btn:disabled {
  opacity: 0.5;
  pointer-events: none;
}

.size-xs {
  height: 28px;
  padding: 0 10px;
  font-size: 12px;
  font-weight: 400;
  gap: 4px;
}

.size-sm {
  height: 27px;
  padding: 0 12px;
  font-size: 13px;
  gap: 6px;
}

.size-md {
  padding: 9px 16px;
  font-size: 14px;
  gap: 8px;
}

.is-primary {
  background: var(--aui-ink);
  color: var(--aui-on-primary);
  box-shadow: var(--aui-shadow-filled-highlight);
}
.is-primary:hover {
  opacity: 0.9;
}

.is-accent {
  background: var(--aui-accent);
  color: var(--aui-on-accent);
  box-shadow: var(--aui-shadow-filled-highlight);
}
.is-accent:hover {
  background: var(--aui-accent-ink);
}

.is-success {
  background: var(--aui-success);
  color: var(--aui-on-accent);
  box-shadow: var(--aui-shadow-filled-highlight);
}
.is-success:hover {
  filter: brightness(0.95);
}

.is-secondary {
  background: var(--aui-surface);
  color: var(--aui-ink);
  box-shadow: var(--aui-shadow-btn);
}
.is-secondary:hover {
  background: var(--aui-inset);
}
.is-secondary[aria-expanded="true"] {
  background: var(--aui-hover);
}

.is-ghost {
  background: var(--aui-hover-strong);
  color: var(--aui-ink);
}
.is-ghost:hover {
  background: var(--aui-line-strong);
}

.is-quiet {
  background: transparent;
  color: var(--aui-ink);
}
.is-quiet:hover {
  background: var(--aui-hover);
}
</style>
