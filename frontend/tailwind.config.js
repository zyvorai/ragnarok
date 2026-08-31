// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        primary: {
          50: '#f0f1f3',
          100: '#d8dbe1',
          200: '#b8bec9',
          300: '#939bab',
          400: 'var(--color-primary-400)',
          500: 'var(--color-primary-500)',
          600: 'var(--color-primary-600)',
          700: 'var(--color-primary-700)',
          800: '#2e3443',
          900: '#1f2533',
        },
        // Status colors
        success: {
          DEFAULT: '#4ade80',
          light: '#6ee7a0',
          dark: '#22c55e',
        },
        warning: {
          DEFAULT: '#facc15',
          light: '#fde047',
          dark: '#eab308',
        },
        danger: {
          DEFAULT: '#ef4444',
          light: '#f87171',
          dark: '#dc2626',
        },
        info: {
          DEFAULT: '#60a5fa',
          light: '#93c5fd',
          dark: '#3b82f6',
        },
        // Resource colors
        cpu: '#4ade80',
        memory: '#60a5fa',
        disk: '#a78bfa',
        network: '#22d3ee',
        axiom: {
          DEFAULT: '#3b82f6',
          ai: '#a855f7',
        },
        secure: {
          bg: 'var(--ed-bg, #f5f5f7)',
          surface: 'var(--ed-bg-alt, #ffffff)',
          elevated: 'var(--ed-bg-elevated, #ffffff)',
          border: 'var(--ed-border, #d2d2d7)',
          'border-strong': 'var(--ed-border-strong, #c6c6c8)',
        },
        editorial: {
          bg: 'var(--ed-bg)',
          alt: 'var(--ed-bg-alt)',
          ink: 'var(--ed-ink)',
          muted: 'var(--ed-ink-secondary)',
          accent: 'var(--ed-accent)',
        },
        surface: {
          50: 'var(--color-surface-50)',
          100: 'var(--color-surface-100)',
          200: 'var(--color-surface-200)',
          300: 'var(--color-surface-300)',
          400: 'var(--color-surface-400)',
        },
      },
      fontFamily: {
        sans: ['IBM Plex Sans', 'system-ui', 'sans-serif'],
        display: ['Sora', 'IBM Plex Sans', 'sans-serif'],
        mono: ['IBM Plex Mono', 'ui-monospace', 'Menlo', 'monospace'],
      },
    },
  },
  plugins: [],
}
