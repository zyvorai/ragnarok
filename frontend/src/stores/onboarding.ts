// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { create } from "zustand";
import { persist } from "zustand/middleware";

/** The two "explored the product" steps a user completes once. The other
 * two checklist items (cluster connected, first VM created) reflect live
 * state and are computed in OnboardingBanner itself, not stored here. */
interface OnboardingState {
  spotlightOpened: boolean;
  shortcutsViewed: boolean;
  dismissed: boolean;
  markSpotlightOpened: () => void;
  markShortcutsViewed: () => void;
  dismiss: () => void;
}

export const useOnboardingStore = create<OnboardingState>()(
  persist(
    (set) => ({
      spotlightOpened: false,
      shortcutsViewed: false,
      dismissed: false,
      markSpotlightOpened: () => set({ spotlightOpened: true }),
      markShortcutsViewed: () => set({ shortcutsViewed: true }),
      dismiss: () => set({ dismissed: true }),
    }),
    { name: "ragnarok-onboarding" },
  ),
);
