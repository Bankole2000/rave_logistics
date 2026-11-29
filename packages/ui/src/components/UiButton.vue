<script setup lang="ts">
import type { UiButtonVariant } from '../types';

withDefaults(
  defineProps<{
    variant?: UiButtonVariant;
    type?: 'button' | 'submit' | 'reset';
    disabled?: boolean;
  }>(),
  { variant: 'primary', type: 'button', disabled: false },
);

defineEmits<{ click: [event: MouseEvent] }>();
</script>

<template>
  <button
    :type="type"
    :disabled="disabled"
    :class="['rave-button', `rave-button--${variant}`]"
    @click="$emit('click', $event)"
  >
    <slot />
  </button>
</template>

<style>
.rave-button {
  min-height: var(--rave-target-size);
  padding: var(--rave-space-2) var(--rave-space-4);
  border: 1px solid transparent;
  border-radius: var(--rave-radius-md);
  font-family: var(--rave-font-family);
  font-size: var(--rave-font-size-md);
  font-weight: var(--rave-font-weight-medium);
  line-height: var(--rave-line-height-tight);
  cursor: pointer;
}
.rave-button:focus-visible {
  outline: 2px solid var(--rave-color-focus);
  outline-offset: 2px;
}
.rave-button:disabled {
  cursor: not-allowed;
  opacity: 0.6;
}
.rave-button--primary {
  background: var(--rave-color-brand);
  color: var(--rave-color-brand-contrast);
}
.rave-button--primary:hover:not(:disabled) {
  background: var(--rave-color-brand-hover);
}
.rave-button--secondary {
  background: var(--rave-color-surface);
  border-color: var(--rave-color-border);
  color: var(--rave-color-text);
}
.rave-button--secondary:hover:not(:disabled) {
  background: var(--rave-color-background);
}
</style>
