// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ReactNode } from "react";
import { ExternalLink, Scale } from "lucide-react";
import { useTranslation } from "react-i18next";
import {
  ZYVOR_CONTACT_URL,
  ZYVOR_DOCS_URL,
  ZYVOR_PRIVACY_URL,
  ZYVOR_TERMS_URL,
  ZYVOR_URL,
} from "@/components/ZyvorBrand";

const linkClass =
  "text-orange-400 hover:text-orange-300 font-medium underline-offset-2 hover:underline inline-flex items-center gap-0.5";

function LegalLink({ href, children }: { href: string; children: ReactNode }) {
  return (
    <a href={href} target="_blank" rel="noopener noreferrer" className={linkClass}>
      {children}
      <ExternalLink className="h-3 w-3 opacity-70" aria-hidden />
    </a>
  );
}

/** Compact license line for footers and login. */
export function ZyvorLicenseLinks({ className = "" }: { className?: string }) {
  const { t } = useTranslation();
  return (
    <p className={`text-[11px] text-slate-500 leading-relaxed ${className}`.trim()}>
      {t("license.proprietary")}{" "}
      <LegalLink href={ZYVOR_TERMS_URL}>{t("license.terms")}</LegalLink>
      {" · "}
      <LegalLink href={ZYVOR_PRIVACY_URL}>{t("license.privacy")}</LegalLink>
      {" · "}
      <a href="mailto:legal@zyvor.dev" className={linkClass}>
        legal@zyvor.dev
      </a>
    </p>
  );
}

/** Settings / help panel — mirrors customer bundle LICENSE & legal section. */
export function ZyvorLicensePanel() {
  const { t } = useTranslation();
  return (
    <div className="space-y-4 text-sm text-slate-300">
      <p className="text-slate-400 leading-relaxed">{t("license.summary")}</p>
      <ul className="space-y-2 text-slate-400">
        <li>
          <span className="text-slate-500">{t("license.bundleFiles")}</span>
          <ul className="mt-1 ml-4 list-disc text-xs font-mono text-slate-500 space-y-0.5">
            <li>LICENSE</li>
            <li>LEGAL-INDEX.txt</li>
            <li>ZYVOR-COMPANY-TERMS.md</li>
            <li>docs/legal/</li>
          </ul>
        </li>
        <li className="text-xs leading-relaxed">{t("license.bundleHint")}</li>
      </ul>
      <div className="flex flex-wrap gap-3 pt-1">
        <LegalLink href={ZYVOR_TERMS_URL}>{t("license.terms")}</LegalLink>
        <LegalLink href={ZYVOR_PRIVACY_URL}>{t("license.privacy")}</LegalLink>
        <LegalLink href={ZYVOR_CONTACT_URL}>{t("license.contact")}</LegalLink>
        <LegalLink href={ZYVOR_DOCS_URL}>{t("license.docs")}</LegalLink>
        <LegalLink href={ZYVOR_URL}>zyvor.dev</LegalLink>
      </div>
    </div>
  );
}

export function ZyvorLicenseSettingsSection() {
  const { t } = useTranslation();
  return (
    <div className="bg-surface-100 border border-primary-700/20 rounded-lg">
      <div className="flex items-center gap-2 px-4 py-3 border-b border-primary-700/20">
        <Scale className="h-4 w-4 text-primary-400" />
        <h3 className="text-sm font-semibold text-white">{t("license.sectionTitle")}</h3>
      </div>
      <div className="p-4">
        <ZyvorLicensePanel />
      </div>
    </div>
  );
}
