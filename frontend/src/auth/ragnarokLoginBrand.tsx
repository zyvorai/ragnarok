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
  type LoginOrb,
  type PremiumLoginShellProps,
} from "@/components/PremiumLoginShell";
import { AuthPageControls } from "@/components/auth/AuthPageControls";
import { useThemeStore } from "@/stores/theme";
import { useRagnarokLoginContent } from "@/auth/useRagnarokLoginContent";

export const REMEMBER_USERNAME_KEY = "ragnarok.login.username";
export const REMEMBER_FLAG_KEY = "ragnarok.login.remember";

// eslint-disable-next-line react-refresh/only-export-components -- module also exports RagnarokLogo/RagnarokAuthShell components; not worth splitting for HMR granularity.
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

/** A handful of slow embers drifting through the hero pane — Ragnarok's one
 * bit of signature motion. Sparse, small, and off entirely under
 * prefers-reduced-motion (see .login-ember-field in the stylesheet). */
const LOGIN_ORBS: LoginOrb[] = [
  { size: 4, top: "18%", left: "72%", delay: "0s", duration: "14s", hue: "amber" },
  { size: 3, top: "62%", left: "85%", delay: "3s", duration: "18s", hue: "blue" },
  { size: 5, top: "78%", left: "12%", delay: "6s", duration: "16s", hue: "amber" },
  { size: 3, top: "34%", left: "6%", delay: "9s", duration: "20s", hue: "violet" },
  { size: 4, top: "8%", left: "42%", delay: "2s", duration: "17s", hue: "amber" },
];

// eslint-disable-next-line react-refresh/only-export-components -- module also exports RagnarokLogo/RagnarokAuthShell components; not worth splitting for HMR granularity.
export function resolveLoginAccent(): LoginAccent {
  const raw = import.meta.env.VITE_LOGIN_ACCENT?.trim().toLowerCase();
  if (raw && LOGIN_ACCENTS.includes(raw as LoginAccent)) {
    return raw as LoginAccent;
  }
  return "steel";
}

export function RagnarokLogo({ accent = resolveLoginAccent() }: { accent?: LoginAccent }) {
  return (
    <div
      className={`w-14 h-14 rounded-xl flex items-center justify-center bg-[#161B24] border border-[#1F2937] ${
        accent === "steel" ? "text-slate-300" : "text-blue-400"
      }`}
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
    theme === "steel" ? "login-page-steel" : "",
    theme === "aurora" ? "login-page-aurora" : "",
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
      orbs={LOGIN_ORBS}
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
