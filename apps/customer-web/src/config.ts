// Public configuration, built into the app (.env.example). Never put secrets here.
export const DEFAULT_API_URL = 'http://127.0.0.1:18082';

/** api's URL: VITE_API_URL, or the local default when it is unset or blank. */
export function apiUrl(env: Partial<ImportMetaEnv> = import.meta.env): string {
  const value = env.VITE_API_URL?.trim();
  return value ? value : DEFAULT_API_URL;
}
