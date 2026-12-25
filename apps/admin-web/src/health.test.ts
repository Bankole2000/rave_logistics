import { describe, expect, it, vi } from 'vitest';
import { flushPromises, mount } from '@vue/test-utils';
import { createPinia } from 'pinia';
import { createApiClient, type Health } from '@rave/api-contract';
import { apiUrl, DEFAULT_API_URL } from './config';
import { checkHealth } from './health';
import { useHealthStore } from './stores/health';
import HomeView from './views/HomeView.vue';

function json(status: number, body: unknown): Response {
  return new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });
}

/** A client whose fetch answers with `answer` (a Response, or an error to throw). */
function clientAnswering(answer: Response | Error) {
  const fetch = vi.fn<(request: Request) => Promise<Response>>();
  if (answer instanceof Error) fetch.mockRejectedValue(answer);
  else fetch.mockResolvedValue(answer);
  return { client: createApiClient({ baseUrl: 'http://127.0.0.1:18082', fetch }), fetch };
}

const ok: Health = { status: 'ok', database: 'ok', version: '0.1.0' };
const down: Health = { status: 'unavailable', database: 'unavailable', version: '0.1.0' };

/** Mounts the home page with its store already refreshed through `client`. */
async function homeWith(answer: Response | Error) {
  const pinia = createPinia();
  const { client } = clientAnswering(answer);
  const store = useHealthStore(pinia);
  // Stub the store's default client so the page's own refresh on mount uses the mock too.
  const refresh = store.refresh;
  store.refresh = () => refresh(client);
  const wrapper = mount(HomeView, { global: { plugins: [pinia] } });
  await flushPromises();
  return wrapper;
}

describe('apiUrl', () => {
  it('uses VITE_API_URL when set', () => {
    expect(apiUrl({ VITE_API_URL: 'https://api.example.test' })).toBe('https://api.example.test');
  });

  it('falls back to the local api when unset or blank', () => {
    expect(apiUrl({})).toBe(DEFAULT_API_URL);
    expect(apiUrl({ VITE_API_URL: '  ' })).toBe(DEFAULT_API_URL);
  });
});

describe('checkHealth', () => {
  it('calls GET /health and reports ok', async () => {
    const { client, fetch } = clientAnswering(json(200, ok));
    expect(await checkHealth(client)).toEqual({ kind: 'ok', health: ok });
    expect(fetch.mock.calls[0]?.[0].url).toBe('http://127.0.0.1:18082/health');
  });

  it("reports a 503 health body as api's own unavailable report", async () => {
    const { client } = clientAnswering(json(503, down));
    expect(await checkHealth(client)).toEqual({ kind: 'unavailable', health: down });
  });

  it('reports a network failure as unreachable', async () => {
    const { client } = clientAnswering(new TypeError('Failed to fetch'));
    expect(await checkHealth(client)).toEqual({ kind: 'unreachable', reason: 'Failed to fetch' });
  });

  it('reports any other response as unreachable', async () => {
    const { client } = clientAnswering(new Response('Bad gateway', { status: 502 }));
    expect(await checkHealth(client)).toEqual({ kind: 'unreachable', reason: 'api answered with HTTP 502' });
  });
});

describe('HomeView', () => {
  it('shows api, database and version when api is healthy', async () => {
    const wrapper = await homeWith(json(200, ok));
    expect(wrapper.get('[data-test="status"]').attributes('data-status')).toBe('ok');
    expect(wrapper.get('[data-test="database"]').attributes('data-status')).toBe('ok');
    expect(wrapper.get('[data-test="version"]').text()).toBe('0.1.0');
  });

  it('shows the unavailable state when api reports its database down', async () => {
    const wrapper = await homeWith(json(503, down));
    expect(wrapper.get('[data-test="status"]').attributes('data-status')).toBe('unavailable');
    expect(wrapper.get('[data-test="database"]').attributes('data-status')).toBe('unavailable');
  });

  it('says api is unreachable instead of failing silently', async () => {
    const wrapper = await homeWith(new TypeError('Failed to fetch'));
    const message = wrapper.get('[data-test="unreachable"]');
    expect(message.text()).toContain("api can't be reached at");
    expect(message.text()).toContain('Failed to fetch');
    expect(wrapper.find('[data-test="health"]').exists()).toBe(false);
  });
});
