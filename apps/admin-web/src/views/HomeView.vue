<script setup lang="ts">
import { onMounted } from 'vue';
import { StatusBadge, UiButton, UiCard } from '@rave/ui';
import { apiUrl } from '../config';
import { useHealthStore } from '../stores/health';

const health = useHealthStore();
const url = apiUrl();

onMounted(() => health.refresh());
</script>

<template>
  <UiCard title="Platform status">
    <p v-if="!health.result" data-test="checking">Checking api…</p>
    <div v-else-if="health.result.kind === 'unreachable'" data-test="unreachable">
      <StatusBadge status="unavailable" label="Unreachable" />
      <p>
        api can't be reached at <code>{{ url }}</code>. Start it with <code>just api dev</code>, or check
        <code>VITE_API_URL</code>.
      </p>
      <p class="detail">
        {{ health.result.reason }}
      </p>
    </div>
    <dl v-else data-test="health">
      <dt>api</dt>
      <dd>
        <StatusBadge :status="health.result.health.status" data-test="status" />
      </dd>
      <dt>Database</dt>
      <dd>
        <StatusBadge :status="health.result.health.database" data-test="database" />
      </dd>
      <dt>Version</dt>
      <dd data-test="version">
        {{ health.result.health.version }}
      </dd>
    </dl>
    <template #footer>
      <UiButton variant="secondary" :disabled="health.loading" @click="health.refresh()">
        Check again
      </UiButton>
    </template>
  </UiCard>
</template>

<style scoped>
dl {
  display: grid;
  grid-template-columns: max-content 1fr;
  gap: var(--rave-space-2) var(--rave-space-4);
  margin: 0;
}
dd {
  margin: 0;
}
.detail {
  color: var(--rave-color-text-muted);
  font-size: var(--rave-font-size-sm);
}
</style>
