// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Loader2 } from "lucide-react";
import { useTranslation } from "react-i18next";
import { resolveLoginAccent } from "@/auth/ragnarokLoginBrand";

/** Lightweight fallback while auth route chunks load. */
export default function AuthRouteFallback() {
  const { t } = useTranslation();
  const accent = resolveLoginAccent();
  const accentClass = accent === "blue" ? "" : `login-accent-${accent}`;
  const steelClass = accent === "steel" ? "login-page-steel" : "";

  return (
    <div
      className={`login-page ${accentClass} ${steelClass} min-h-screen flex flex-col items-center justify-center gap-3`.trim()}
    >
      <div className="login-aurora" aria-hidden />
      <Loader2 className="h-9 w-9 animate-spin text-slate-400" aria-hidden />
      <p className="text-sm text-slate-500">{t("login.loadingAuth")}</p>
    </div>
  );
}
