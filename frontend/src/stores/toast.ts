// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { create } from "zustand";

export interface Toast {
  id: string;
  message: string;
  type: "success" | "error" | "info";
  createdAt: number;
}

interface ToastState {
  toasts: Toast[];
  /** Every toast ever raised this session, capped -- independent of the
   * visible 5-slot `toasts` stack, which auto-dismisses/timeouts on its
   * own schedule. Powers NotificationBell. */
  history: Toast[];
  lastSeenAt: number;
  addToast: (message: string, type?: Toast["type"]) => void;
  removeToast: (id: string) => void;
  markSeen: () => void;
}

const MAX_TOASTS = 5;
const MAX_HISTORY = 20;
const toastTimers = new Map<string, ReturnType<typeof setTimeout>>();

// crypto.randomUUID() requires a secure context (HTTPS/localhost); fall back
// to a non-cryptographic id when serving over plain HTTP.
function generateToastId(): string {
  if (typeof crypto !== "undefined" && typeof crypto.randomUUID === "function") {
    return crypto.randomUUID();
  }
  return `${Date.now()}-${Math.random().toString(36).slice(2)}`;
}

export const useToastStore = create<ToastState>((set) => ({
  toasts: [],
  history: [],
  lastSeenAt: 0,
  addToast: (message, type = "info") => {
    const id = generateToastId();
    const toast: Toast = { id, message, type, createdAt: Date.now() };
    set((state) => {
      let toasts = [...state.toasts, toast];
      // Remove oldest toasts if we exceed the maximum
      while (toasts.length > MAX_TOASTS) {
        const oldest = toasts[0];
        const timer = toastTimers.get(oldest.id);
        if (timer) {
          clearTimeout(timer);
          toastTimers.delete(oldest.id);
        }
        toasts = toasts.slice(1);
      }
      const history = [toast, ...state.history].slice(0, MAX_HISTORY);
      return { toasts, history };
    });
    const timer = setTimeout(() => {
      toastTimers.delete(id);
      set((state) => ({
        toasts: state.toasts.filter((t) => t.id !== id),
      }));
    }, 5000);
    toastTimers.set(id, timer);
  },
  removeToast: (id) => {
    const timer = toastTimers.get(id);
    if (timer) {
      clearTimeout(timer);
      toastTimers.delete(id);
    }
    set((state) => ({
      toasts: state.toasts.filter((t) => t.id !== id),
    }));
  },
  markSeen: () => set({ lastSeenAt: Date.now() }),
}));
