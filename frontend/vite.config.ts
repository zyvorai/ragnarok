// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import path from 'path'

export default defineConfig({
  plugins: [react()],
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src'),
    },
  },
  optimizeDeps: {
    // @novnc/novnc's browser.js uses a top-level `await`; other files in the package
    // `require()` it (CJS-style, via a babel interop helper), which esbuild's CJS<->ESM
    // conversion during dependency pre-bundling always rejects -- a synchronous `require()`
    // fundamentally cannot resolve an async module's exports, regardless of target. That
    // crashes the *entire* dev server on the first request, not just the VNC page. Exclude it
    // from pre-bundling so Vite serves it on-demand as native ESM instead, which browsers
    // handle top-level await in natively.
    exclude: ['@novnc/novnc'],
    esbuildOptions: {
      target: 'esnext',
    },
  },
  build: {
    target: 'esnext',
    rollupOptions: {
      output: {
        manualChunks: {
          'vendor-react': ['react', 'react-dom', 'react-router-dom'],
          'vendor-charts': ['recharts'],
          'vendor-terminal': ['xterm', 'xterm-addon-fit', 'xterm-addon-web-links'],
        },
      },
    },
  },
  server: {
    port: 3000,
    proxy: {
      // Proxy to backend HTTP port (ensure TLS_ENABLED=false for local dev)
      '/api': {
        target: process.env.VITE_API_URL || 'http://localhost:5010',
        changeOrigin: true,
      },
      '/ws': {
        target: process.env.VITE_WS_URL || 'ws://localhost:5010',
        ws: true,
      },
    },
  },
  test: {
    globals: true,
    environment: 'jsdom',
    setupFiles: './src/test/setup.ts',
  },
})
