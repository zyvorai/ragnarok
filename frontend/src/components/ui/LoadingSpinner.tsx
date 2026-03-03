import { RefreshCw } from "lucide-react";

interface LoadingSpinnerProps {
  message?: string;
  className?: string;
}

export default function LoadingSpinner({ message = "Loading...", className = "text-white" }: LoadingSpinnerProps) {
  return (
    <div className={`flex items-center gap-2 ${className}`} role="status" aria-live="polite">
      <RefreshCw className="h-5 w-5 animate-spin" />
      {message}
    </div>
  );
}
