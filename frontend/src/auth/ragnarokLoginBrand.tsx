// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { Server } from "lucide-react";
import { ZYVOR_URL, ZyvorHelpStrip } from "@/components/ZyvorBrand";
import CompositeModeBanner from "@/components/confidential/CompositeModeBanner";
import {
  PremiumLoginShell,
  type LoginAccent,
  type PremiumLoginShellProps,
} from "@/components/PremiumLoginShell";
import { AuthPageControls } from "@/components/auth/AuthPageControls";
import { useThemeStore } from "@/stores/theme";
import { useRagnarokLoginContent } from "@/auth/useRagnarokLoginContent";

export const REMEMBER_USERNAME_KEY = "ragnarok.login.username";
export const REMEMBER_FLAG_KEY = "ragnarok.login.remember";

export const RAGNAROK_OIDC_REDIRECT_URI =
  typeof window !== "undefined" ? `${window.location.origin}/auth/callback` : "/auth/callback";

const LOGIN_ACCENTS: LoginAccent[] = [
  "blue",
  "amber",
  "orange",
  "violet",
  "rose",
  "cyan",
  "copper",
  "steel",
];

export function resolveLoginAccent(): LoginAccent {
  const raw = import.meta.env.VITE_LOGIN_ACCENT?.trim().toLowerCase();
  if (raw && LOGIN_ACCENTS.includes(raw as LoginAccent)) {
    return raw as LoginAccent;
  }
  return "steel";
}

export function RagnarokLogo({ accent = resolveLoginAccent() }: { accent?: LoginAccent }) {
  const gradient =
    accent === "steel"
      ? "from-zinc-300 via-slate-500 to-slate-800 shadow-zinc-500/30"
      : "from-violet-400 via-purple-600 to-indigo-800 shadow-violet-500/40";

  return (
    <div
      className={`w-14 h-14 rounded-2xl flex items-center justify-center bg-gradient-to-br ${gradient} shadow-xl border border-white/20`}
    >
      <Server className="h-7 w-7 text-white drop-shadow" />
    </div>
  );
}

type RagnarokAuthShellProps = Omit<
  PremiumLoginShellProps,
  | "accent"
  | "logo"
  | "productName"
  | "productSubtitle"
  | "heroHeadline"
  | "heroSubheadline"
  | "pills"
  | "features"
  | "footer"
  | "themeSwitcher"
  | "pageThemeClass"
> & {
  showFeatures?: boolean;
  showSkipToContent?: boolean;
};

export function RagnarokAuthShell({
  showFeatures = true,
  showSkipToContent = true,
  ...rest
}: RagnarokAuthShellProps) {
  const { t, i18n } = useTranslation();
  const theme = useThemeStore((s) => s.theme);
  const setTheme = useThemeStore((s) => s.setTheme);
  const {
    heroHeadline,
    heroSubheadline,
    productSubtitle,
    mobileSubtitle,
    panelTitle,
    panelSubtitle,
    features,
    pills,
  } = useRagnarokLoginContent();

  const resolvedPanelTitle = rest.panelTitle ?? panelTitle;

  useEffect(() => {
    const stored = useThemeStore.getState().theme;
    setTheme(stored);
  }, [setTheme]);

  useEffect(() => {
    document.title = `${resolvedPanelTitle} · Ragnarok`;
    return () => {
      document.title = "Ragnarok";
    };
  }, [resolvedPanelTitle, i18n.language]);

  useEffect(() => {
    const meta = document.createElement("meta");
    meta.name = "robots";
    meta.content = "noindex, nofollow";
    document.head.appendChild(meta);
    return () => {
      meta.remove();
    };
  }, []);

  const accent = resolveLoginAccent();
  const pageThemeClass = [
    theme === "light" ? "login-page-light" : "",
    accent === "steel" && theme !== "light" ? "login-page-steel" : "",
  ]
    .filter(Boolean)
    .join(" ");

  return (
    <PremiumLoginShell
      accent={accent}
      pageThemeClass={pageThemeClass}
      themeSwitcher={<AuthPageControls />}
      productName="Ragnarok"
      productSubtitle={productSubtitle}
      mobileSubtitle={mobileSubtitle}
      logo={<RagnarokLogo accent={accent} />}
      heroHeadline={heroHeadline}
      heroSubheadline={heroSubheadline}
      pills={pills}
      features={showFeatures ? features : []}
      panelTitle={resolvedPanelTitle}
      panelSubtitle={rest.panelSubtitle ?? panelSubtitle}
      footer={
        <div className="pb-4 shrink-0 text-center space-y-2 px-4">
          <CompositeModeBanner compact className="mx-auto max-w-md justify-center" />
          <p className="text-xs text-slate-500">
            Ragnarok by{" "}
            <a
              href={ZYVOR_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="text-orange-400 hover:text-orange-300 font-medium"
            >
              Zyvor AI Labs
            </a>
            {" · "}
            <span className="text-slate-400">Aether trust fabric</span>
          </p>
          <ZyvorHelpStrip className="max-w-md mx-auto" />
        </div>
      }
      showSkipToContent={showSkipToContent}
      skipToContentLabel={t("login.skipToForm")}
      {...rest}
    />
  );
}
