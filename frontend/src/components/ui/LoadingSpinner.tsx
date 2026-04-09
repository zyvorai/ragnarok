import { RefreshCw } from "lucide-react";

interface LoadingSpinnerProps {
  message?: string;
  className?: string;
}

export default function LoadingSpinner({ message = "Loading...", className = "text-slate-400" }: LoadingSpinnerProps) {
  return (
    <div className={`flex items-center gap-2 text-sm ${className}`} role="status" aria-live="polite">
      <RefreshCw className="h-4 w-4 animate-spin text-primary-400" />
      {message}
    </div>
  );
}
