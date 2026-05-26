// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useTranslation } from "react-i18next";
import { RefreshCw } from "lucide-react";
import type { BackendReachability } from "@/auth/pingBackend";

export function LoginBackendStatus({
  status,
  onRetry,
}: {
  status: BackendReachability;
  onRetry: () => void;
}) {
  const { t } = useTranslation();

  const dotClass =
    status === "online"
      ? "bg-emerald-400 shadow-[0_0_6px_rgba(52,211,153,0.5)]"
      : status === "degraded"
        ? "bg-amber-400 shadow-[0_0_6px_rgba(251,191,36,0.45)]"
        : status === "offline"
          ? "bg-red-400 shadow-[0_0_6px_rgba(248,113,113,0.4)]"
          : "bg-slate-500 animate-pulse";

  const statusLabel = t(`login.backend.${status}`);

  return (
    <div
      className="mt-5 space-y-1"
      role="status"
      aria-live="polite"
      aria-label={statusLabel}
    >
      <div className="flex items-center justify-center gap-2 text-[10px] text-slate-500">
        <span className={`w-1.5 h-1.5 rounded-full shrink-0 ${dotClass}`} aria-hidden />
        <span>{statusLabel}</span>
        {status === "offline" || status === "degraded" ? (
          <button
            type="button"
            onClick={onRetry}
            aria-label={t("login.backend.retry")}
            className="inline-flex items-center gap-1 text-violet-400/90 hover:text-violet-300 transition-colors"
          >
            <RefreshCw className="h-3 w-3" aria-hidden />
            {t("login.backend.retry")}
          </button>
        ) : null}
      </div>
      {status === "degraded" ? (
        <p className="text-[10px] text-amber-500/90 text-center leading-relaxed">{t("login.backend.degradedHint")}</p>
      ) : null}
    </div>
  );
}
