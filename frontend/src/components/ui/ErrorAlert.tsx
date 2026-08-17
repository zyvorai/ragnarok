// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

interface ErrorAlertProps {
  message: string;
  onDismiss?: () => void;
  className?: string;
}

export default function ErrorAlert({ message, onDismiss, className = "mb-4 p-4" }: ErrorAlertProps) {
  return (
    <div
      className={`error-alert-surface bg-danger/10 border border-danger rounded text-danger animate-fade-in ${className}`}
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
