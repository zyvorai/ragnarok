// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef, useState } from "react";
import { CheckCircle, AlertTriangle, Info, X } from "lucide-react";
import { useToastStore, type Toast } from "@/stores/toast";

const EXIT_MS = 180;

/**
 * The store removes toasts immediately (manual dismiss or its own 5s
 * timer) with no notion of an exit transition. To animate either kind of
 * removal, this component keeps its own trailing copy of the toast list —
 * a toast that disappears from the store keeps rendering here for one
 * more tick with the exit class, then actually drops.
 */
export default function ToastContainer() {
  const toasts = useToastStore((s) => s.toasts);
  const removeToastFromStore = useToastStore((s) => s.removeToast);
  const [displayToasts, setDisplayToasts] = useState<Toast[]>(toasts);
  const [exiting, setExiting] = useState<Set<string>>(new Set());
  const prevIdsRef = useRef<Set<string>>(new Set(toasts.map((t) => t.id)));

  useEffect(() => {
    const currentIds = new Set(toasts.map((t) => t.id));
    const removedIds = [...prevIdsRef.current].filter((id) => !currentIds.has(id));
    const newToasts = toasts.filter((t) => !prevIdsRef.current.has(t.id));
    prevIdsRef.current = currentIds;

    if (newToasts.length > 0) {
      setDisplayToasts((prev) => [...prev, ...newToasts]);
    }
    if (removedIds.length > 0) {
      setExiting((prev) => new Set([...prev, ...removedIds]));
      setTimeout(() => {
        setDisplayToasts((prev) => prev.filter((t) => !removedIds.includes(t.id)));
        setExiting((prev) => {
          const next = new Set(prev);
          removedIds.forEach((id) => next.delete(id));
          return next;
        });
      }, EXIT_MS);
    }
  }, [toasts]);

  if (displayToasts.length === 0) return null;

  return (
    <div className="fixed bottom-4 right-4 z-50 space-y-2 max-w-sm">
      {displayToasts.map((toast) => {
        const Icon =
          toast.type === "success"
            ? CheckCircle
            : toast.type === "error"
              ? AlertTriangle
              : Info;
        const color =
          toast.type === "success"
            ? "border-success bg-success/10 text-success"
            : toast.type === "error"
              ? "border-danger bg-danger/10 text-danger"
              : "border-info bg-info/10 text-info";

        return (
          <div
            key={toast.id}
            className={`toast-surface flex items-start gap-3 p-4 border rounded-lg ${color} ${
              exiting.has(toast.id) ? "toast-exiting" : "animate-slide-in"
            }`}
            role="alert"
          >
            <Icon className="h-5 w-5 flex-shrink-0 mt-0.5" />
            <p className="text-sm flex-1">{toast.message}</p>
            <button
              onClick={() => removeToastFromStore(toast.id)}
              className="flex-shrink-0 opacity-60 hover:opacity-100"
              aria-label="Dismiss"
            >
              <X className="h-4 w-4" />
            </button>
          </div>
        );
      })}
    </div>
  );
}
