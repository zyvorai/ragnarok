// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { create } from "zustand";
import { persist } from "zustand/middleware";

interface ClusterState {
  selectedClusterId: string | null;
  setSelectedClusterId: (id: string | null) => void;
}

export const useClusterStore = create<ClusterState>()(
  persist(
    (set) => ({
      selectedClusterId: null,
      setSelectedClusterId: (id) => set({ selectedClusterId: id }),
    }),
    { name: "ragnarok-cluster" },
  ),
);
