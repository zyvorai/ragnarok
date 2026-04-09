/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        // Coral-Terracotta Orange theme (matching VirtCraft / GuestKit)
        primary: {
          50: '#fef3f0',
          100: '#fde4dd',
          200: '#fcc8b9',
          300: '#faa48a',
          400: '#ff9173', // light coral
          500: '#de7356', // primary brand — Pantone 7416 C inspired
          600: '#c45e42',
          700: '#b4553c', // dark terracotta
          800: '#8f4432',
          900: '#6e352a',
        },
        // Status colors matching VirtCraft theme
        success: {
          DEFAULT: '#32cd32',
          light: '#4ade80',
          dark: '#22a722',
        },
        warning: {
          DEFAULT: '#ffc800',
          light: '#ffd740',
          dark: '#e0a800',
        },
        danger: {
          DEFAULT: '#dc322f',
          light: '#ef4444',
          dark: '#b91c1c',
        },
        info: {
          DEFAULT: '#6496ff',
          light: '#93b4ff',
          dark: '#4a7ae0',
        },
        // Resource colors
        cpu: '#32cd32',
        memory: '#6496ff',
        disk: '#de7356',
        network: '#64dcdc',
        // Surface colors (dark theme)
        surface: {
          50: '#1a1f2e',
          100: '#161b27',
          200: '#121722',
          300: '#0e1219',
          400: '#0b0f15',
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
