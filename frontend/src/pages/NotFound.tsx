// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Link } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { Home, LogIn, SearchX } from "lucide-react";
import EditorialPage from "@/components/editorial/EditorialPage";
import { useAuthStore } from "@/stores/auth";

export default function NotFound() {
  const { t } = useTranslation();
  const isAuthenticated = useAuthStore((s) => s.isAuthenticated);

  return (
    <EditorialPage>
      <div
        className="dash-card mx-auto max-w-md rounded-xl p-8 text-center"
        data-testid="not-found"
      >
        <div className="mx-auto mb-6 flex h-20 w-20 items-center justify-center rounded-xl border border-[#1F2937] bg-[#161B24]">
          <SearchX className="h-9 w-9 text-[var(--ed-ink-secondary)]" aria-hidden />
        </div>
        <p className="mb-2 text-5xl font-extrabold tracking-tight text-[var(--ed-ink)]">
          {t("notFound.code")}
        </p>
        <h1 className="mb-2 text-xl font-bold text-[var(--ed-ink)]">{t("notFound.title")}</h1>
        <p className="mb-8 text-sm leading-relaxed text-[var(--ed-ink-secondary)]">
          {t("notFound.description")}
        </p>
        <div className="flex flex-wrap items-center justify-center gap-3">
          {isAuthenticated ? (
            <Link to="/" className="btn-primary inline-flex items-center gap-2">
              <Home className="h-4 w-4" aria-hidden />
              {t("notFound.backHome")}
            </Link>
          ) : (
            <Link to="/login" className="btn-primary inline-flex items-center gap-2">
              <LogIn className="h-4 w-4" aria-hidden />
              {t("notFound.signIn")}
            </Link>
          )}
          {isAuthenticated ? (
            <Link to="/vms" className="btn-secondary inline-flex items-center gap-2">
              {t("nav.vms")}
            </Link>
          ) : null}
        </div>
      </div>
    </EditorialPage>
  );
}
