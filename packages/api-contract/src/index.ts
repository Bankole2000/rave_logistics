// Typed client for apps/api (ADR-006). Request and response shapes come from src/schema.ts,
// which openapi-typescript generates from openapi.json: `just api-contract generate`.
import createClient, { type Client, type ClientOptions } from 'openapi-fetch';
import type { components, operations, paths } from './schema';

export type { components, operations, paths };

/** A schema from the api contract, e.g. `Schema<'Health'>`. */
export type Schema<Name extends keyof components['schemas']> = components['schemas'][Name];

export type Health = Schema<'Health'>;
/** The body of every api error response: `{ error: { code, message } }`. */
export type ErrorBody = Schema<'ErrorBody'>;

export type ApiClient = Client<paths>;

export interface ApiClientOptions extends Omit<ClientOptions, 'baseUrl'> {
  /** The api's URL, e.g. http://127.0.0.1:18082 (clients read it from VITE_API_URL). */
  baseUrl: string;
}

/** Creates a typed client: `client.GET('/health')` returns `{ data: Health }` or `{ error }`. */
export function createApiClient({ baseUrl, ...options }: ApiClientOptions): ApiClient {
  return createClient<paths>({ baseUrl: baseUrl.replace(/\/+$/, ''), ...options });
}

/** True when a value has the standard error body shape, e.g. an `error` from the client. */
export function isErrorBody(value: unknown): value is ErrorBody {
  if (typeof value !== 'object' || value === null || !('error' in value)) return false;
  const detail = (value as { error: unknown }).error;
  return (
    typeof detail === 'object' &&
    detail !== null &&
    typeof (detail as { code?: unknown }).code === 'string' &&
    typeof (detail as { message?: unknown }).message === 'string'
  );
}
