import type { ApiClient, Health } from '@rave/api-contract';

/** What the page shows about api: its health report, or that it couldn't be reached. */
export type HealthResult =
  { kind: 'ok' | 'unavailable'; health: Health } | { kind: 'unreachable'; reason: string };

/**
 * Calls `GET /health`. A 200 or 503 with a health body is api's own report; a network error,
 * a CORS refusal or any other response means api is unreachable.
 */
export async function checkHealth(client: ApiClient): Promise<HealthResult> {
  try {
    const { data, error, response } = await client.GET('/health');
    const health = data ?? (response.status === 503 ? error : undefined);
    if (health && typeof health.status === 'string') {
      return { kind: health.status === 'ok' ? 'ok' : 'unavailable', health };
    }
    return { kind: 'unreachable', reason: `api answered with HTTP ${response.status}` };
  } catch (cause) {
    return { kind: 'unreachable', reason: cause instanceof Error ? cause.message : String(cause) };
  }
}
