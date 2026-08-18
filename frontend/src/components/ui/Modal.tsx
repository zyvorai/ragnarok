// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useRef, type ReactNode, type RefObject } from "react";

interface ModalProps {
  open: boolean;
  onClose: () => void;
  titleId: string;
  descriptionId?: string;
  /** Element to focus when the dialog opens. Defaults to the first
   * focusable element inside the panel. */
  initialFocusRef?: RefObject<HTMLElement | null>;
  size?: "sm" | "md" | "lg";
  zIndex?: number;
  className?: string;
  children: ReactNode;
}

const SIZE_CLASS: Record<NonNullable<ModalProps["size"]>, string> = {
  sm: "max-w-sm",
  md: "max-w-md",
  lg: "max-w-lg",
};

/**
 * Shared dialog primitive: backdrop, glass panel, Tab focus-trap, initial
 * focus, Escape-to-close, body-scroll lock, and full dialog ARIA. Content
 * (header/body/footer) is entirely up to the caller via `children` — this
 * only owns behavior, generalized from what `ConfirmDialog` already did
 * correctly on its own.
 */
export default function Modal({
  open,
  onClose,
  titleId,
  descriptionId,
  initialFocusRef,
  size = "md",
  zIndex = 50,
  className = "",
  children,
}: ModalProps) {
  const panelRef = useRef<HTMLDivElement>(null);
  const triggerRef = useRef<HTMLElement | null>(null);

  const handleKeyDown = useCallback(
    (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        onClose();
        return;
      }
      if (e.key === "Tab") {
        const focusable = panelRef.current?.querySelectorAll<HTMLElement>(
          'button, [href], input, select, textarea, [tabindex]:not([tabindex="-1"])',
        );
        if (!focusable || focusable.length === 0) return;
        const first = focusable[0];
        const last = focusable[focusable.length - 1];
        if (e.shiftKey && document.activeElement === first) {
          e.preventDefault();
          last.focus();
        } else if (!e.shiftKey && document.activeElement === last) {
          e.preventDefault();
          first.focus();
        }
      }
    },
    [onClose],
  );

  useEffect(() => {
    if (!open) return;
    triggerRef.current = document.activeElement as HTMLElement | null;
    const toFocus = initialFocusRef?.current ?? panelRef.current?.querySelector<HTMLElement>(
      'button, [href], input, select, textarea, [tabindex]:not([tabindex="-1"])',
    );
    toFocus?.focus();

    const prevOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    document.addEventListener("keydown", handleKeyDown);
    return () => {
      document.body.style.overflow = prevOverflow;
      document.removeEventListener("keydown", handleKeyDown);
      triggerRef.current?.focus?.();
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open, handleKeyDown]);

  if (!open) return null;

  return (
    <div
      className="fixed inset-0 flex items-center justify-center bg-black/70 p-4"
      style={{ zIndex }}
      onClick={onClose}
      role="dialog"
      aria-modal="true"
      aria-labelledby={titleId}
      aria-describedby={descriptionId}
    >
      <div
        ref={panelRef}
        className={`dash-card rounded-2xl shadow-2xl w-full animate-fade-in overflow-hidden ${SIZE_CLASS[size]} ${className}`}
        onClick={(e) => e.stopPropagation()}
      >
        <div className="modal-traffic-lights">
          <button
            type="button"
            onClick={onClose}
            aria-label="Close"
            className="modal-traffic-dot modal-traffic-close"
          />
          <span className="modal-traffic-dot modal-traffic-inert" aria-hidden="true" data-tone="amber" />
          <span className="modal-traffic-dot modal-traffic-inert" aria-hidden="true" data-tone="green" />
        </div>
        {children}
      </div>
    </div>
  );
}
