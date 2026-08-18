// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useRef, useState } from "react";
import ConfirmDialog from "@/components/ConfirmDialog";

interface ConfirmOptions {
  title?: string;
  confirmLabel?: string;
  destructive?: boolean;
}

interface ConfirmState extends ConfirmOptions {
  message: string;
}

/**
 * Promise-based replacement for window.confirm() that renders the app's
 * ConfirmDialog instead of a native dialog. Native confirm()/alert() block
 * the render thread until dismissed, which freezes automated browser
 * control (and is jarring for real users too) — this hook avoids that.
 */
export function useConfirm() {
  const [state, setState] = useState<ConfirmState | null>(null);
  const resolver = useRef<((value: boolean) => void) | null>(null);

  const confirm = useCallback((message: string, options: ConfirmOptions = {}) => {
    setState({ message, ...options });
    return new Promise<boolean>((resolve) => {
      resolver.current = resolve;
    });
  }, []);

  const handleConfirm = useCallback(() => {
    resolver.current?.(true);
    resolver.current = null;
    setState(null);
  }, []);

  const handleCancel = useCallback(() => {
    resolver.current?.(false);
    resolver.current = null;
    setState(null);
  }, []);

  const confirmDialog = (
    <ConfirmDialog
      open={state !== null}
      title={state?.title ?? "Confirm"}
      message={state?.message ?? ""}
      confirmLabel={state?.confirmLabel ?? "Confirm"}
      destructive={state?.destructive ?? false}
      onConfirm={handleConfirm}
      onCancel={handleCancel}
    />
  );

  return { confirm, confirmDialog };
}
