/// <reference types="vitest/config" />
import { readFileSync } from 'node:fs';
import path from 'node:path';

import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';

const pkg = JSON.parse(readFileSync(new URL('./package.json', import.meta.url), 'utf8')) as {
  version: string;
};

// vite.config.ts — frontend build and vitest configuration.
// Port 1420 is reserved for the Tauri dev mode (tauri.conf.json devUrl);
// strictPort stops Vite from silently moving to another port and breaking
// beforeDevCommand.
export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: {
    alias: {
      '@': path.resolve(import.meta.dirname, 'src'),
    },
  },
  // The browser demo reports the frontend version through the same command
  // name as the desktop build, so About is never blank outside Tauri.
  define: {
    __APP_VERSION__: JSON.stringify(pkg.version),
  },
  clearScreen: false,
  server: {
    // Bound to every interface so the browser demo can also be opened from a
    // container or another device on the network. Only the demo catalog is
    // served: there is no local data behind this port.
    host: true,
    port: 1420,
    strictPort: true,
    watch: { ignored: ['**/src-tauri/**'] },
  },
  build: {
    target: 'es2022',
    sourcemap: false,
    rollupOptions: {
      output: {
        // Long-lived libraries get their own chunks: an application release no
        // longer invalidates the cached React or animation runtime, and no
        // single chunk crosses the 500 kB warning line.
        manualChunks: {
          react: ['react', 'react-dom', 'react-router-dom'],
          query: ['@tanstack/react-query'],
          motion: ['motion'],
          i18n: ['i18next', 'react-i18next'],
        },
      },
    },
  },
  test: {
    environment: 'jsdom',
    globals: true,
    setupFiles: ['src/test/setup.ts'],
    include: ['src/**/__tests__/**/*.test.{ts,tsx}'],
    coverage: {
      provider: 'v8',
      reporter: ['text', 'lcov'],
      include: ['src/api/**', 'src/lib/**', 'src/hooks/**', 'src/store/**'],
      exclude: ['src/**/__tests__/**', 'src/test/**'],
      // Floors apply to the logic layers, not to JSX: a pixel change must not
      // fail the build, but an untested reducer or parser must.
      thresholds: {
        statements: 70,
        branches: 60,
        functions: 70,
        lines: 70,
      },
    },
  },
});
