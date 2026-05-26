// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { create } from "zustand";
import { persist, createJSONStorage } from "zustand/middleware";

export type ThemeId = "dark" | "light" | "midnight" | "obsidian" | "aurora";

export const THEME_OPTIONS: { id: ThemeId; label: string; description: string }[] = [
  { id: "dark", label: "Ragnarok Dark", description: "Default metallic slate" },
  { id: "midnight", label: "Midnight", description: "Deeper near-black" },
  { id: "obsidian", label: "Obsidian", description: "Blue-black enterprise" },
  { id: "aurora", label: "Aurora", description: "Northern lights accents" },
  { id: "light", label: "Light", description: "Day mode" },
];

export function applyThemeToDocument(theme: ThemeId) {
  const root = document.documentElement;
  root.setAttribute("data-theme", theme);
  root.classList.remove("dark", "light");
  root.classList.add(theme === "light" ? "light" : "dark");
}

interface ThemeState {
  theme: ThemeId;
  setTheme: (theme: ThemeId) => void;
  cycleTheme: () => void;
}

export const useThemeStore = create<ThemeState>()(
  persist(
    (set, get) => ({
      theme: "dark",
      setTheme: (theme) => {
        applyThemeToDocument(theme);
        set({ theme });
      },
      cycleTheme: () => {
        const order: ThemeId[] = ["dark", "midnight", "obsidian", "aurora", "light"];
        const idx = order.indexOf(get().theme);
        const next = order[(idx + 1) % order.length];
        applyThemeToDocument(next);
        set({ theme: next });
      },
    }),
    {
      name: "ragnarok-theme",
      storage: createJSONStorage(() => localStorage),
      onRehydrateStorage: () => (state) => {
        if (state?.theme) applyThemeToDocument(state.theme);
      },
    },
  ),
);

applyThemeToDocument(useThemeStore.getState().theme);
