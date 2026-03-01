import { RefreshCw } from "lucide-react";

interface LoadingSpinnerProps {
  message?: string;
}

export default function LoadingSpinner({ message = "Loading..." }: LoadingSpinnerProps) {
  return (
    <div className="text-white flex items-center gap-2" role="status" aria-live="polite">
      <RefreshCw className="h-5 w-5 animate-spin" />
      {message}
    </div>
  );
}
