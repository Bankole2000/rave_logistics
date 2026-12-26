import { createApiClient, type ApiClient } from '@rave/api-contract';
import { apiUrl } from './config';

/** The typed api client, on the URL from public configuration. */
export const api: ApiClient = createApiClient({ baseUrl: apiUrl() });
