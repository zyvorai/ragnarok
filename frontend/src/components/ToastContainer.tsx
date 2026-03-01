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
            ? "border-green-500 bg-green-500/10 text-green-400"
            : toast.type === "error"
              ? "border-red-500 bg-red-500/10 text-red-400"
              : "border-blue-500 bg-blue-500/10 text-blue-400";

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
