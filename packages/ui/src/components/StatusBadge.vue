<script setup lang="ts">
import { computed } from 'vue';
import { statusLabels, type Status } from '../types';

const props = defineProps<{
  /** A health value from `GET /health`; anything else shows as unknown. */
  status?: Status | string | null;
  /** Replaces the default label, e.g. "Database: OK". */
  label?: string;
}>();

const resolved = computed<Status>(() =>
  props.status === 'ok' || props.status === 'unavailable' ? props.status : 'unknown',
);
</script>

<template>
  <span
    :class="['rave-status', `rave-status--${resolved}`]"
    :data-status="resolved"
    role="status"
  >
    {{ label ?? statusLabels[resolved] }}
  </span>
</template>

<style>
.rave-status {
  display: inline-flex;
  align-items: center;
  gap: var(--rave-space-1);
  padding: var(--rave-space-1) var(--rave-space-2);
  border-radius: var(--rave-radius-full);
  font-family: var(--rave-font-family);
  font-size: var(--rave-font-size-sm);
  font-weight: var(--rave-font-weight-medium);
  line-height: var(--rave-line-height-tight);
}
.rave-status--ok {
  background: var(--rave-color-ok-background);
  color: var(--rave-color-ok);
}
.rave-status--unavailable {
  background: var(--rave-color-unavailable-background);
  color: var(--rave-color-unavailable);
}
.rave-status--unknown {
  background: var(--rave-color-unknown-background);
  color: var(--rave-color-unknown);
}
</style>
