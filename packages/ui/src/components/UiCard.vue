<script setup lang="ts">
defineProps<{
  /** Optional heading; the `header` slot replaces it. */
  title?: string;
}>();
</script>

<template>
  <section class="rave-card">
    <header
      v-if="title || $slots.header"
      class="rave-card__header"
    >
      <slot name="header">
        <h2 class="rave-card__title">
          {{ title }}
        </h2>
      </slot>
    </header>
    <div class="rave-card__body">
      <slot />
    </div>
    <footer
      v-if="$slots.footer"
      class="rave-card__footer"
    >
      <slot name="footer" />
    </footer>
  </section>
</template>

<style>
.rave-card {
  background: var(--rave-color-surface);
  border: 1px solid var(--rave-color-border);
  border-radius: var(--rave-radius-lg);
  color: var(--rave-color-text);
  font-family: var(--rave-font-family);
  padding: var(--rave-space-4);
}
.rave-card__header {
  margin-bottom: var(--rave-space-3);
}
.rave-card__title {
  margin: 0;
  font-size: var(--rave-font-size-lg);
  font-weight: var(--rave-font-weight-bold);
  line-height: var(--rave-line-height-tight);
}
.rave-card__footer {
  margin-top: var(--rave-space-4);
}
</style>
