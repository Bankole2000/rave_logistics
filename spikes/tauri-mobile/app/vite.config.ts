import { defineConfig } from 'vite';

// Port 13090 (outside the apps' 13001-13014). `tauri android dev` sets TAURI_DEV_HOST so the
// device can reach the dev server.
const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
  clearScreen: false,
  server: {
    host: host || '127.0.0.1',
    port: 13090,
    strictPort: true,
    hmr: host ? { protocol: 'ws', host, port: 13091 } : undefined,
    watch: { ignored: ['**/src-tauri/**'] },
  },
  build: { target: 'safari13' },
});
