/// <reference types="vitest/config" />
import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vite';

// The UI's dev server for Tauri (tauri.conf.json, build.devUrl) on port 13011 (TECHNICAL.md, Local
// development). strictPort makes a clash fail loudly. `tauri android dev` sets TAURI_DEV_HOST to an
// address the device or emulator can reach; otherwise the server stays on 127.0.0.1.
const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
  plugins: [vue()],
  clearScreen: false,
  envPrefix: ['VITE_', 'TAURI_ENV_'],
  server: {
    host: host || '127.0.0.1',
    port: 13011,
    strictPort: true,
    hmr: host ? { protocol: 'ws', host, port: 13021 } : undefined,
    // Rust sources rebuild through tauri dev, not Vite.
    watch: { ignored: ['**/src-tauri/**'] },
  },
  build: {
    // Tauri's webviews: WebView2 (Windows), WKWebView (macOS, iOS), WebKitGTK (Linux), Android WebView.
    target: process.env.TAURI_ENV_PLATFORM === 'windows' ? 'chrome105' : 'safari13',
  },
  test: {
    environment: 'happy-dom',
    include: ['src/**/*.test.ts'],
  },
});
