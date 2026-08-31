// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { create } from "zustand";
import { persist, createJSONStorage } from "zustand/middleware";

/** Light editorial (default) or dark product slabs. */
export type ThemeId = "light" | "dark";

export const THEME_CYCLE: ThemeId[] = ["light", "dark"];

export const THEME_OPTIONS: { id: ThemeId; label: string; description: string }[] = [
  { id: "light", label: "Light", description: "Apple editorial light" },
  { id: "dark", label: "Dark", description: "Near-black product slabs" },
];

/** Map legacy persisted themes to light | dark. */
export function migrateTheme(raw: unknown): ThemeId {
  if (raw === "dark" || raw === "steel" || raw === "aurora" || raw === "classic" || raw === "midnight" || raw === "obsidian") {
    return "dark";
  }
  if (raw === "light" || raw === "tahoe") return "light";
  return "light";
}

export function applyThemeToDocument(theme: ThemeId) {
  const root = document.documentElement;
  root.classList.remove(
    "steel-theme",
    "aurora-theme",
    "classic-theme",
    "tahoe-theme",
    "light",
    "dark",
    "editorial-light",
    "editorial-dark",
  );
  if (theme === "dark") {
    root.classList.add("editorial-dark", "dark");
  } else {
    root.classList.add("editorial-light");
  }
  root.setAttribute("data-theme", theme);
}

interface ThemeState {
  theme: ThemeId;
  setTheme: (theme: ThemeId) => void;
  cycleTheme: () => void;
}

export const useThemeStore = create<ThemeState>()(
  persist(
    (set, get) => ({
      theme: "light",
      setTheme: (theme) => {
        applyThemeToDocument(theme);
        set({ theme });
      },
      cycleTheme: () => {
        const idx = THEME_CYCLE.indexOf(get().theme);
        const next = THEME_CYCLE[(idx + 1) % THEME_CYCLE.length];
        applyThemeToDocument(next);
        set({ theme: next });
      },
    }),
    {
      name: "ragnarok-theme",
      storage: createJSONStorage(() => localStorage),
      merge: (persisted, current) => {
        const p = persisted as Partial<ThemeState> | undefined;
        const theme = migrateTheme(p?.theme);
        return { ...current, ...p, theme };
      },
      onRehydrateStorage: () => (state) => {
        if (state?.theme) {
          const theme = migrateTheme(state.theme);
          if (theme !== state.theme) state.theme = theme;
          applyThemeToDocument(theme);
        }
      },
    },
  ),
);

applyThemeToDocument(migrateTheme(useThemeStore.getState().theme));
