/// <reference types="vitest/config" />
import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vite';

// vendor-web listens on 127.0.0.1:13003 (TECHNICAL.md, Local development); strictPort makes a
// clash fail loudly instead of moving to another port that api's CORS list doesn't allow.
export default defineConfig({
  plugins: [vue()],
  server: { host: '127.0.0.1', port: 13003, strictPort: true },
  preview: { host: '127.0.0.1', port: 13003, strictPort: true },
  test: {
    environment: 'happy-dom',
    include: ['src/**/*.test.ts'],
  },
});
