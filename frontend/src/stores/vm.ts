// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { create } from "zustand";
import { getVms } from "@/services/api";
import type { VirtualMachine, PaginationParams, VmStatus } from "@/types";

const DEDUP_MS = 2000;

let currentController: AbortController | null = null;

interface VmState {
  vms: VirtualMachine[];
  total: number;
  page: number;
  perPage: number;
  totalPages: number;
  loading: boolean;
  error: string | null;
  lastFetch: number;
  fetchVms: (params?: PaginationParams, force?: boolean) => Promise<VirtualMachine[]>;
  mergeVmUpdate: (vmName: string, newStatus: VmStatus) => void;
}

export const useVmStore = create<VmState>((set, get) => ({
  vms: [],
  total: 0,
  page: 1,
  perPage: 50,
  totalPages: 1,
  loading: true,
  error: null,
  lastFetch: 0,
  fetchVms: async (params, force = false) => {
    const now = Date.now();
    const state = get();
    if (!force && now - state.lastFetch < DEDUP_MS && state.vms.length > 0) {
      return state.vms;
    }

    // Cancel previous in-flight request
    if (currentController) {
      currentController.abort();
    }
    currentController = new AbortController();
    const controller = currentController;

    try {
      const data = await getVms(params, controller.signal);
      if (!controller.signal.aborted) {
        set({
          vms: data.items,
          total: data.total,
          page: data.page,
          perPage: data.per_page,
          totalPages: data.total_pages,
          error: null,
          lastFetch: Date.now(),
          loading: false,
        });
      }
      return data.items;
    } catch {
      if (!controller.signal.aborted) {
        set({ error: "Failed to fetch virtual machines", loading: false });
      }
      return get().vms;
    }
  },
  mergeVmUpdate: (vmName, newStatus) => {
    set((state) => ({
      vms: state.vms.map((vm) =>
        vm.name === vmName ? { ...vm, status: newStatus, updated_at: new Date().toISOString() } : vm
      ),
    }));
  },
}));
