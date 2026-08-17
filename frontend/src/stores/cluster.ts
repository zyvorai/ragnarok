// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { create } from "zustand";
import { persist } from "zustand/middleware";
import type { ClusterInfo } from "@/types";

interface ClusterState {
  selectedClusterId: string | null;
  setSelectedClusterId: (id: string | null) => void;
  /** Not persisted -- refreshed from getClusters() on layout mount, read
   * by ClusterSwitcher and CommandPalette so neither needs it prop-drilled. */
  clusters: ClusterInfo[];
  setClusters: (clusters: ClusterInfo[]) => void;
}

export const useClusterStore = create<ClusterState>()(
  persist(
    (set) => ({
      selectedClusterId: null,
      setSelectedClusterId: (id) => set({ selectedClusterId: id }),
      clusters: [],
      setClusters: (clusters) => set({ clusters }),
    }),
    { name: "ragnarok-cluster", partialize: (state) => ({ selectedClusterId: state.selectedClusterId }) },
  ),
);
