// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Link } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { Home, LogIn, SearchX } from "lucide-react";
import { useAuthStore } from "@/stores/auth";

export default function NotFound() {
  const { t } = useTranslation();
  const isAuthenticated = useAuthStore((s) => s.isAuthenticated);

  return (
    <div className="flex flex-col items-center justify-center py-16 px-4 max-w-md mx-auto text-center">
      <div className="w-20 h-20 rounded-2xl bg-gradient-to-br from-violet-500/20 to-indigo-600/10 border border-violet-500/25 flex items-center justify-center mb-6">
        <SearchX className="h-9 w-9 text-violet-400/90" aria-hidden />
      </div>
      <p className="text-5xl font-extrabold tracking-tight text-gradient mb-2">{t("notFound.code")}</p>
      <h1 className="text-xl font-bold text-white mb-2">{t("notFound.title")}</h1>
      <p className="text-sm text-slate-400 leading-relaxed mb-8">{t("notFound.description")}</p>
      <div className="flex flex-wrap items-center justify-center gap-3">
        {isAuthenticated ? (
          <Link
            to="/"
            className="inline-flex items-center gap-2 px-4 py-2.5 rounded-lg text-sm font-medium bg-primary-600 text-white hover:bg-primary-500 transition-colors"
          >
            <Home className="h-4 w-4" aria-hidden />
            {t("notFound.backHome")}
          </Link>
        ) : (
          <Link
            to="/login"
            className="inline-flex items-center gap-2 px-4 py-2.5 rounded-lg text-sm font-medium bg-primary-600 text-white hover:bg-primary-500 transition-colors"
          >
            <LogIn className="h-4 w-4" aria-hidden />
            {t("notFound.signIn")}
          </Link>
        )}
        {isAuthenticated ? (
          <Link
            to="/vms"
            className="inline-flex items-center gap-2 px-4 py-2.5 rounded-lg text-sm font-medium border border-primary-700/30 text-slate-300 hover:bg-slate-700/50 transition-colors"
          >
            {t("nav.vms")}
          </Link>
        ) : null}
      </div>
    </div>
  );
}
