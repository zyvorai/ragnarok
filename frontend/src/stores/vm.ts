import { create } from "zustand";
import { getVms } from "@/services/api";
import type { VirtualMachine } from "@/types";

const DEDUP_MS = 2000;

let currentController: AbortController | null = null;

interface VmState {
  vms: VirtualMachine[];
  loading: boolean;
  error: string | null;
  lastFetch: number;
  fetchVms: (force?: boolean) => Promise<VirtualMachine[]>;
}

export const useVmStore = create<VmState>((set, get) => ({
  vms: [],
  loading: true,
  error: null,
  lastFetch: 0,
  fetchVms: async (force = false) => {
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
      const data = await getVms(controller.signal);
      if (!controller.signal.aborted) {
        set({ vms: data.vms, error: null, lastFetch: Date.now(), loading: false });
      }
      return data.vms;
    } catch {
      if (!controller.signal.aborted) {
        set({ error: "Failed to fetch virtual machines", loading: false });
      }
      return get().vms;
    }
  },
}));
