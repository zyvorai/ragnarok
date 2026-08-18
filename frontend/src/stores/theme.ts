// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { create } from "zustand";
import { persist, createJSONStorage } from "zustand/middleware";

export type ThemeId = "dark" | "steel" | "aurora" | "classic" | "tahoe";

export const THEME_CYCLE: ThemeId[] = ["dark", "steel", "aurora", "classic", "tahoe"];

export const THEME_OPTIONS: { id: ThemeId; label: string; description: string }[] = [
  { id: "dark", label: "Dark", description: "Default slate shell" },
  { id: "steel", label: "Steel", description: "Machina steel dashboard" },
  { id: "aurora", label: "Aurora", description: "Prismatic northern lights" },
  { id: "classic", label: "Classic", description: "Zinc & iron, hyper2kvm style" },
  { id: "tahoe", label: "Tahoe Light", description: "macOS-Tahoe-style light theme" },
];

/** Map legacy persisted themes to the 5-theme set. */
export function migrateTheme(raw: unknown): ThemeId {
  if (raw === "light") return "dark";
  if (raw === "midnight" || raw === "obsidian") return "steel";
  if (raw === "steel" || raw === "aurora" || raw === "dark" || raw === "classic" || raw === "tahoe") return raw;
  return "tahoe";
}

export function applyThemeToDocument(theme: ThemeId) {
  const root = document.documentElement;
  root.classList.remove("steel-theme", "aurora-theme", "classic-theme", "tahoe-theme", "light", "dark");
  if (theme === "tahoe") {
    root.classList.add("tahoe-theme");
  } else {
    root.classList.add("dark");
    if (theme === "steel") root.classList.add("steel-theme");
    else if (theme === "aurora") root.classList.add("aurora-theme");
    else if (theme === "classic") root.classList.add("classic-theme");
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
      theme: "tahoe",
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
