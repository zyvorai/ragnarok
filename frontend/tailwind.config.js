/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        // Metallic Dark Grey theme
        primary: {
          50: '#f0f1f3',
          100: '#d8dbe1',
          200: '#b8bec9',
          300: '#939bab',
          400: '#7a8494',   // steel blue-grey
          500: '#5c6577',   // primary brand — metallic slate
          600: '#4a5264',
          700: '#3d4455',   // gunmetal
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
        // Surface colors — metallic dark grey
        surface: {
          50: '#2a2d35',   // lighter card
          100: '#232730',  // card bg
          200: '#1c1f27',  // sidebar/elevated
          300: '#16181f',  // page bg
          400: '#111318',  // deepest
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
