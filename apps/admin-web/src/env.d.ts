/// <reference types="vite/client" />

interface ImportMetaEnv {
  /** api's URL (public configuration; .env.example). */
  readonly VITE_API_URL?: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
