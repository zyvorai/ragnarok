// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { create } from "zustand";

export interface Toast {
  id: string;
  message: string;
  type: "success" | "error" | "info";
}

interface ToastState {
  toasts: Toast[];
  addToast: (message: string, type?: Toast["type"]) => void;
  removeToast: (id: string) => void;
}

const MAX_TOASTS = 5;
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
  addToast: (message, type = "info") => {
    const id = generateToastId();
    set((state) => {
      let toasts = [...state.toasts, { id, message, type }];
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
      return { toasts };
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
}));
