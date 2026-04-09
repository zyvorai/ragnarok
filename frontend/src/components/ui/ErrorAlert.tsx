interface ErrorAlertProps {
  message: string;
  onDismiss?: () => void;
  className?: string;
}

export default function ErrorAlert({ message, onDismiss, className = "mb-4 p-4" }: ErrorAlertProps) {
  return (
    <div
      className={`bg-danger/10 border border-danger rounded text-danger ${className}`}
      role="alert"
    >
      {message}
      {onDismiss && (
        <button
          type="button"
          onClick={onDismiss}
          className="ml-2 underline text-sm focus:outline-none focus-visible:ring-2 focus-visible:ring-red-400 rounded"
          aria-label="Dismiss error"
        >
          Dismiss
        </button>
      )}
    </div>
  );
}
