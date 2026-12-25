// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Link } from "react-router-dom";
import { useTranslation } from "react-i18next";

export default function NotFound() {
  const { t } = useTranslation();
  return (
    <div className="py-24 text-center" data-testid="not-found">
      <h1 className="text-3xl font-semibold">{t("notFound.title", "Page not found")}</h1>
      <p className="mt-4">
        <Link to="/" className="text-[var(--ed-accent)]">
          {t("nav.dashboard")}
        </Link>
      </p>
    </div>
  );
}
