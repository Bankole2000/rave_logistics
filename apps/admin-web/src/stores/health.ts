import { defineStore } from 'pinia';
import { ref } from 'vue';
import type { ApiClient } from '@rave/api-contract';
import { api } from '../api';
import { checkHealth, type HealthResult } from '../health';

export const useHealthStore = defineStore('health', () => {
  const result = ref<HealthResult | null>(null);
  const loading = ref(false);

  async function refresh(client: ApiClient = api): Promise<void> {
    loading.value = true;
    try {
      result.value = await checkHealth(client);
    } finally {
      loading.value = false;
    }
  }

  return { result, loading, refresh };
});
