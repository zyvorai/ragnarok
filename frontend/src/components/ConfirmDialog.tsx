// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useId, useRef } from "react";
import { AlertTriangle } from "lucide-react";
import Modal from "@/components/ui/Modal";

interface ConfirmDialogProps {
  open: boolean;
  title: string;
  message: string;
  confirmLabel?: string;
  onConfirm: () => void;
  onCancel: () => void;
  destructive?: boolean;
}

export default function ConfirmDialog({
  open,
  title,
  message,
  confirmLabel = "Confirm",
  onConfirm,
  onCancel,
  destructive = false,
}: ConfirmDialogProps) {
  const cancelRef = useRef<HTMLButtonElement>(null);
  const uniqueId = useId();
  const titleId = `confirm-title-${uniqueId}`;
  const messageId = `confirm-message-${uniqueId}`;

  return (
    <Modal
      open={open}
      onClose={onCancel}
      titleId={titleId}
      descriptionId={messageId}
      initialFocusRef={cancelRef}
      size="sm"
      className="p-6"
    >
      <div className="flex items-start gap-3 mb-4">
        <AlertTriangle
          className={`h-6 w-6 flex-shrink-0 mt-0.5 ${destructive ? "text-red-400" : "text-amber-400"}`}
          aria-hidden="true"
        />
        <div>
          <h3 id={titleId} className="section-title !mt-0 !text-lg">
            {title}
          </h3>
          <p id={messageId} className="text-slate-400 text-sm mt-1">
            {message}
          </p>
        </div>
      </div>
      <div className="flex justify-end gap-3">
        <button ref={cancelRef} onClick={onCancel} className="btn-secondary px-4 py-2">
          Cancel
        </button>
        <button
          onClick={onConfirm}
          className={`px-4 py-2 text-white rounded-lg transition-colors ${
            destructive ? "bg-red-600 hover:bg-red-700" : "btn-primary"
          }`}
        >
          {confirmLabel}
        </button>
      </div>
    </Modal>
  );
}
