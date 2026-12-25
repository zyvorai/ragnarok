// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useTranslation } from "react-i18next";
import { KeyRound, RefreshCw, Shield, Users } from "lucide-react";

export function LoginAuthMethods({
  loading,
  configError,
  onRetry,
  localEnabled,
  oidcEnabled,
  ldapEnabled,
}: {
  loading: boolean;
  configError?: boolean;
  onRetry?: () => void;
  localEnabled: boolean;
  oidcEnabled: boolean;
  ldapEnabled: boolean;
}) {
  const { t } = useTranslation();

  if (configError) {
    return (
      <div className="mb-5 flex flex-col sm:flex-row sm:items-center gap-2 text-center lg:text-left" role="status">
        <p className="text-[10px] text-amber-400/90 leading-relaxed flex-1">
          {t("login.authMethods.configError")}
        </p>
        {onRetry ? (
          <button
            type="button"
            onClick={onRetry}
            className="login-auth-control h-8! text-[10px] mx-auto lg:mx-0 shrink-0"
          >
            <RefreshCw className="h-3 w-3" aria-hidden />
            {t("login.authMethods.retry")}
          </button>
        ) : null}
      </div>
    );
  }

  if (loading) {
    return (
      <div className="mb-5 h-6 flex items-center justify-center lg:justify-start">
        <span className="text-[10px] text-slate-600 animate-pulse">{t("login.authMethods.loading")}</span>
      </div>
    );
  }

  const methods = [
    localEnabled
      ? { key: "local", label: t("login.authMethods.local"), icon: KeyRound, active: true }
      : null,
    oidcEnabled
      ? { key: "oidc", label: t("login.authMethods.oidc"), icon: Shield, active: true }
      : null,
    ldapEnabled
      ? { key: "ldap", label: t("login.authMethods.ldap"), icon: Users, active: true }
      : null,
  ].filter(Boolean) as { key: string; label: string; icon: typeof KeyRound; active: boolean }[];

  if (methods.length === 0) return null;

  return (
    <div
      className="mb-5 flex flex-wrap gap-1.5 justify-center lg:justify-start"
      aria-label={t("login.authMethods.label")}
      role="list"
    >
      {methods.map((m) => {
        const Icon = m.icon;
        return (
          <span key={m.key} role="listitem" className="login-stat-pill text-[10px]">
            <Icon className="w-3 h-3 opacity-80" aria-hidden />
            {m.label}
          </span>
        );
      })}
    </div>
  );
}
