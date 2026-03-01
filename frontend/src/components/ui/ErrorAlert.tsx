interface ErrorAlertProps {
  message: string;
  onDismiss?: () => void;
}

export default function ErrorAlert({ message, onDismiss }: ErrorAlertProps) {
  return (
    <div
      className="mb-4 p-4 bg-red-500/10 border border-red-500 rounded text-red-400"
      role="alert"
    >
      {message}
      {onDismiss && (
        <button onClick={onDismiss} className="ml-2 underline text-sm">
          Dismiss
        </button>
      )}
    </div>
  );
}
