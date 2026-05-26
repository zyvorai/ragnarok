// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useTranslation } from "react-i18next";
import { Clock, Loader2, X } from "lucide-react";
import { useSessionExpiryWarning } from "@/hooks/useSessionExpiryWarning";
import { useToastStore } from "@/stores/toast";

export default function SessionExpiryBanner() {
  const { t } = useTranslation();
  const addToast = useToastStore((s) => s.addToast);
  const { visible, secondsLeft, minutesLeft, extending, dismiss, extendSession } =
    useSessionExpiryWarning();

  if (!visible || secondsLeft == null) return null;

  const handleExtend = async () => {
    const ok = await extendSession();
    if (ok) {
      addToast(t("session.extendSuccess"), "success");
      dismiss();
    } else {
      addToast(t("session.extendFailed"), "error");
    }
  };

  return (
    <div
      data-session-expiry-banner
      className="px-4 py-2.5 flex items-center justify-between gap-3 bg-amber-500/10 border-b border-amber-500/30"
      role="status"
      aria-live="polite"
    >
      <div className="flex items-center gap-2.5 min-w-0">
        <Clock className="h-4 w-4 text-amber-400 shrink-0" aria-hidden />
        <p className="text-sm text-amber-100/95 leading-snug">
          {secondsLeft >= 60
            ? t("session.expiringMinutes", { minutes: minutesLeft ?? 1 })
            : t("session.expiringSeconds", { seconds: secondsLeft })}
        </p>
      </div>
      <div className="flex items-center gap-2 shrink-0">
        <button
          type="button"
          onClick={() => void handleExtend()}
          disabled={extending}
          className="text-xs font-medium px-2.5 py-1 rounded-md bg-amber-500/20 text-amber-200 hover:bg-amber-500/30 transition-colors disabled:opacity-60"
        >
          {extending ? (
            <Loader2 className="h-3.5 w-3.5 animate-spin" aria-hidden />
          ) : (
            t("session.staySignedIn")
          )}
        </button>
        <button
          type="button"
          onClick={dismiss}
          className="p-1 rounded-md text-amber-300/80 hover:text-amber-100 hover:bg-amber-500/15 transition-colors"
          aria-label={t("login.banner.dismiss")}
        >
          <X className="h-4 w-4" aria-hidden />
        </button>
      </div>
    </div>
  );
}
