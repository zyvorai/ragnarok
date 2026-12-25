// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Check, Copy } from "lucide-react";
import { RAGNAROK_OIDC_REDIRECT_URI } from "@/auth/ragnarokLoginBrand";

export function SsoSetupPanel() {
  const { t } = useTranslation();
  const [copied, setCopied] = useState(false);

  const copyUri = async () => {
    try {
      await navigator.clipboard.writeText(RAGNAROK_OIDC_REDIRECT_URI);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 2000);
    } catch {
      /* clipboard denied */
    }
  };

  return (
    <details className="mt-3 group">
      <summary className="text-[10px] text-slate-500 text-center cursor-pointer list-none marker:content-none hover:text-slate-400 transition-colors">
        <span className="underline decoration-slate-600 underline-offset-2 group-open:no-underline">
          {t("login.ssoSetup")}
        </span>
      </summary>
      <div className="mt-2 rounded-lg border border-slate-700/50 bg-slate-900/30 p-3">
        <p className="text-[10px] text-slate-500 leading-relaxed mb-2">{t("login.redirectUriHint")}</p>
        <div className="flex items-stretch gap-1.5">
          <code className="flex-1 text-[10px] text-slate-400 break-all leading-relaxed px-2 py-1.5 rounded-sm bg-slate-950/50 border border-slate-700/40">
            {RAGNAROK_OIDC_REDIRECT_URI}
          </code>
          <button
            type="button"
            onClick={() => void copyUri()}
            className="login-auth-control shrink-0 h-auto! px-2.5"
            aria-label={t("login.copyRedirectUri")}
          >
            {copied ? (
              <Check className="h-3.5 w-3.5 text-emerald-400" aria-hidden />
            ) : (
              <Copy className="h-3.5 w-3.5" aria-hidden />
            )}
          </button>
        </div>
        {copied ? (
          <p className="text-[10px] text-emerald-400/90 mt-1.5 text-center" role="status">
            {t("login.redirectUriCopied")}
          </p>
        ) : null}
      </div>
    </details>
  );
}
