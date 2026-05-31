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
        aether: {
          DEFAULT: '#3b82f6',
          ai: '#a855f7',
        },
        secure: {
          bg: '#0A0C11',
          surface: '#11151C',
          elevated: '#161B24',
          border: '#1F2937',
          'border-strong': '#374151',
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
        sans: ['Inter', 'system-ui', 'Avenir', 'Helvetica', 'Arial', 'sans-serif'],
        mono: ['JetBrains Mono', 'Fira Code', 'monospace'],
      },
    },
  },
  plugins: [],
}
