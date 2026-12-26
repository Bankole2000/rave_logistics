<script setup lang="ts">
defineProps<{
  /** App name shown in the header; the `brand` slot replaces it. */
  title: string;
}>();
</script>

<template>
  <div class="rave-shell">
    <header class="rave-shell__header">
      <slot name="brand">
        <span class="rave-shell__title">{{ title }}</span>
      </slot>
      <div
        v-if="$slots.actions"
        class="rave-shell__actions"
      >
        <slot name="actions" />
      </div>
    </header>
    <main class="rave-shell__content">
      <slot />
    </main>
  </div>
</template>

<style>
.rave-shell {
  display: flex;
  flex-direction: column;
  min-height: 100vh;
  background: var(--rave-color-background);
  color: var(--rave-color-text);
  font-family: var(--rave-font-family);
  font-size: var(--rave-font-size-md);
  line-height: var(--rave-line-height);
}
.rave-shell__header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--rave-space-4);
  padding: var(--rave-space-3) var(--rave-space-4);
  background: var(--rave-color-surface);
  border-bottom: 1px solid var(--rave-color-border);
}
.rave-shell__title {
  font-size: var(--rave-font-size-lg);
  font-weight: var(--rave-font-weight-bold);
}
.rave-shell__actions {
  display: flex;
  gap: var(--rave-space-2);
}
.rave-shell__content {
  flex: 1;
  padding: var(--rave-space-4);
}
</style>
