// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useMemo, useRef, useState } from "react";
import { useLocation, useNavigate, useSearchParams } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { AlertCircle, Info, LogOut, X } from "lucide-react";
import { friendlyPathFrom } from "@/auth/friendlyPath";
import { safeRedirectPath } from "@/auth/safeRedirectPath";

export type LoginBannerReason = "session_expired" | "signed_out" | "auth_required";

type LoginLocationState = {
  from?: string;
  reason?: LoginBannerReason;
};

function BannerShell({
  children,
  variant,
  onDismiss,
  dismissLabel,
}: {
  children: React.ReactNode;
  variant: "warning" | "info";
  onDismiss?: () => void;
  dismissLabel: string;
}) {
  const className = variant === "warning" ? "login-banner-warning" : "login-banner-info";
  return (
    <div className={`login-banner ${className} flex items-start gap-2.5 mb-6`} role="status" aria-live="polite">
      <div className="flex-1 min-w-0">{children}</div>
      {onDismiss ? (
        <button
          type="button"
          onClick={onDismiss}
          className="shrink-0 text-slate-500 hover:text-slate-300 transition-colors p-0.5"
          aria-label={dismissLabel}
        >
          <X className="h-4 w-4" aria-hidden />
        </button>
      ) : null}
    </div>
  );
}

export function LoginSessionBanner() {
  const { t } = useTranslation();
  const [searchParams] = useSearchParams();
  const location = useLocation();
  const navigate = useNavigate();
  const strippedQuery = useRef(false);
  const [dismissed, setDismissed] = useState(false);
  const [sessionExpiredLatched, setSessionExpiredLatched] = useState(false);

  useEffect(() => {
    if (searchParams.get("reason") === "session_expired") {
      setSessionExpiredLatched(true);
    }
  }, [searchParams]);

  const { reason, from } = useMemo(() => {
    const state = location.state as LoginLocationState | null;
    const queryReason = searchParams.get("reason");
    const resolvedReason: LoginBannerReason | null =
      sessionExpiredLatched || queryReason === "session_expired"
        ? "session_expired"
        : state?.reason === "signed_out"
          ? "signed_out"
          : state?.reason === "auth_required" || state?.from
            ? "auth_required"
            : null;
    const from = state?.from ? safeRedirectPath(state.from, "") : "";
    return { reason: resolvedReason, from: from || undefined };
  }, [location.state, searchParams, sessionExpiredLatched]);

  useEffect(() => {
    if (strippedQuery.current || searchParams.get("reason") !== "session_expired") return;
    strippedQuery.current = true;
    const next = new URLSearchParams(searchParams);
    next.delete("reason");
    const search = next.toString();
    navigate(
      { pathname: "/login", search: search ? `?${search}` : "" },
      { replace: true, state: location.state },
    );
  }, [searchParams, navigate, location.state]);

  if (!reason || dismissed) return null;

  const dismiss = () => setDismissed(true);
  const dismissLabel = t("login.banner.dismiss");

  if (reason === "session_expired") {
    return (
      <BannerShell variant="warning" onDismiss={dismiss} dismissLabel={dismissLabel}>
        <div className="flex items-start gap-2.5">
          <AlertCircle className="h-4 w-4 text-amber-400 shrink-0 mt-0.5" aria-hidden />
          <div>
            <p className="text-sm font-medium text-amber-200">{t("login.banner.sessionExpiredTitle")}</p>
            <p className="text-xs text-amber-200/80 mt-0.5">{t("login.banner.sessionExpiredBody")}</p>
          </div>
        </div>
      </BannerShell>
    );
  }

  if (reason === "signed_out") {
    return (
      <BannerShell variant="info" onDismiss={dismiss} dismissLabel={dismissLabel}>
        <div className="flex items-start gap-2.5">
          <LogOut className="h-4 w-4 text-sky-400 shrink-0 mt-0.5" aria-hidden />
          <p className="text-sm text-sky-200">{t("login.banner.signedOut")}</p>
        </div>
      </BannerShell>
    );
  }

  const destination = from ? friendlyPathFrom(from, t) : null;
  return (
    <BannerShell variant="info" onDismiss={dismiss} dismissLabel={dismissLabel}>
      <div className="flex items-start gap-2.5">
        <Info className="h-4 w-4 text-sky-400 shrink-0 mt-0.5" aria-hidden />
        <p className="text-sm text-sky-200">
          {destination
            ? t("login.banner.authRequiredWithPath", { path: destination })
            : t("login.banner.authRequired")}
        </p>
      </div>
    </BannerShell>
  );
}
