// The client against a mocked fetch. Type assertions (expectTypeOf) are checked by
// `just api-contract typecheck`, which includes this folder.
import { describe, expect, expectTypeOf, it, vi } from 'vitest';
import { createApiClient, isErrorBody, type ErrorBody, type Health } from '../src/index';

function json(status: number, body: unknown): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { 'content-type': 'application/json' },
  });
}

function clientReturning(response: Response) {
  const fetch = vi.fn<(request: Request) => Promise<Response>>().mockResolvedValue(response);
  const client = createApiClient({ baseUrl: 'http://127.0.0.1:18082/', fetch });
  const request = (): Request => {
    const call = fetch.mock.calls[0];
    if (!call) throw new Error('fetch was not called');
    return call[0];
  };
  return { client, fetch, request };
}

describe('createApiClient', () => {
  it('calls GET /health on the base URL and parses an ok response as Health', async () => {
    const health: Health = { status: 'ok', database: 'ok', version: '0.1.0' };
    const { client, fetch, request } = clientReturning(json(200, health));

    const { data, error, response } = await client.GET('/health');

    expect(fetch).toHaveBeenCalledOnce();
    expect(request().method).toBe('GET');
    expect(request().url).toBe('http://127.0.0.1:18082/health');
    expect(response.status).toBe(200);
    expect(error).toBeUndefined();
    expect(data).toEqual(health);
    expectTypeOf(data).toEqualTypeOf<Health | undefined>();
  });

  it('returns a 503 health response as the error, still typed Health', async () => {
    const health: Health = { status: 'unavailable', database: 'unavailable', version: '0.1.0' };
    const { client } = clientReturning(json(503, health));

    const { data, error, response } = await client.GET('/health');

    expect(response.status).toBe(503);
    expect(data).toBeUndefined();
    expect(error).toEqual(health);
    expectTypeOf(error).toEqualTypeOf<Health | undefined>();
  });

  it('parses the standard error body, typed ErrorBody', async () => {
    const body: ErrorBody = { error: { code: 'unauthorized', message: 'Sign in first.' } };
    const { client } = clientReturning(json(401, body));

    const { data, error, response } = await client.GET('/v1/me');

    expect(response.status).toBe(401);
    expect(data).toBeUndefined();
    expect(error).toEqual(body);
    expect(isErrorBody(error)).toBe(true);
    expectTypeOf(error).toEqualTypeOf<ErrorBody | undefined>();
    if (error) expectTypeOf(error.error).toEqualTypeOf<{ code: string; message: string }>();
  });

  it('types request bodies from the contract', async () => {
    const { client, request } = clientReturning(
      json(202, {
        code_id: '00000000-0000-0000-0000-000000000000',
        expires_in_seconds: 300,
        resend_after_seconds: 60,
      }),
    );

    const { data } = await client.POST('/v1/auth/codes', { body: { phone: '0803 123 4567' } });

    expect(request().method).toBe('POST');
    expect(await request().json()).toEqual({ phone: '0803 123 4567' });
    expect(data?.expires_in_seconds).toBe(300);
    // Compile-time only: unknown paths and wrong bodies don't typecheck.
    const neverCalled = () => {
      // @ts-expect-error not a path in the contract
      void client.GET('/no-such-path');
      // @ts-expect-error phone must be a string
      void client.POST('/v1/auth/codes', { body: { phone: 803 } });
    };
    expect(neverCalled).toBeTypeOf('function');
  });
});

describe('isErrorBody', () => {
  it('accepts only { error: { code, message } }', () => {
    expect(isErrorBody({ error: { code: 'not_found', message: 'No such thing.' } })).toBe(true);
    expect(isErrorBody({ error: { code: 'not_found' } })).toBe(false);
    expect(isErrorBody({ status: 'unavailable' })).toBe(false);
    expect(isErrorBody(null)).toBe(false);
    expect(isErrorBody('error')).toBe(false);
  });
});
