// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { CheckCircle, AlertTriangle, Info, X } from "lucide-react";
import { useToastStore } from "@/stores/toast";

export default function ToastContainer() {
  const toasts = useToastStore((s) => s.toasts);
  const removeToast = useToastStore((s) => s.removeToast);

  if (toasts.length === 0) return null;

  return (
    <div className="fixed bottom-4 right-4 z-50 space-y-2 max-w-sm">
      {toasts.map((toast) => {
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
            className={`flex items-start gap-3 p-4 border rounded-lg shadow-lg backdrop-blur-sm ${color}`}
            role="alert"
          >
            <Icon className="h-5 w-5 flex-shrink-0 mt-0.5" />
            <p className="text-sm flex-1">{toast.message}</p>
            <button
              onClick={() => removeToast(toast.id)}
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
