// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { create } from "zustand";
import { persist } from "zustand/middleware";

interface FinderState {
  collapsed: boolean;
  favorites: string[];
  pinned: string[];
  toggleCollapsed: () => void;
  setCollapsed: (v: boolean) => void;
  toggleFavorite: (href: string) => void;
  togglePinned: (href: string) => void;
}

export const useFinderStore = create<FinderState>()(
  persist(
    (set, get) => ({
      // Opt-in: the finder rail is new UI for existing sessions, so it
      // starts hidden until a user explicitly toggles it on.
      collapsed: true,
      favorites: ["/", "/vms", "/intelligence"],
      pinned: [],
      toggleCollapsed: () => set({ collapsed: !get().collapsed }),
      setCollapsed: (collapsed) => set({ collapsed }),
      toggleFavorite: (href) => {
        const fav = get().favorites;
        set({
          favorites: fav.includes(href) ? fav.filter((h) => h !== href) : [...fav, href],
        });
      },
      togglePinned: (href) => {
        const pin = get().pinned;
        set({
          pinned: pin.includes(href) ? pin.filter((h) => h !== href) : [...pin, href],
        });
      },
    }),
    { name: "ragnarok-finder" },
  ),
);
