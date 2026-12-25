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
      '@': path.resolve(import.meta.dirname, './src'),
    },
  },
  build: {
    target: 'esnext',
    rolldownOptions: {
      output: {
        codeSplitting: {
          groups: [{ name: 'vendor-react', test: /node_modules.(react|react-dom|react-router|react-router-dom)./ }],
        },
      },
    },
  },
  server: {
    port: 3000,
    proxy: {
      // Proxy to backend HTTP port (ensure TLS_ENABLED=false for local dev)
      // The sign-in page checks /ready before it enables the form.
      '^/(health|ready)$': {
        target: process.env.VITE_API_URL || 'http://localhost:5010',
        changeOrigin: true,
      },
      '/api': {
        target: process.env.VITE_API_URL || 'http://localhost:5010',
        changeOrigin: true,
      },
    },
  },
  test: {
    globals: true,
    environment: 'jsdom',
    setupFiles: './src/test/setup.ts',
  },
})
