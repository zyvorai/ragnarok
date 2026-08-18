// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect } from "react";
import { useTranslation } from "react-i18next";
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

/**
 * Custom gradient-ring mark (server rack on an attested-trust ring),
 * same construction as zeus-os's ZeusOsLoginLogo — radial core +
 * gradient ring + feGaussianBlur glow — but Ragnarok's own blue accent
 * and server-rack glyph, not zeus's lightning bolt. Colors are
 * hardcoded (not theme CSS vars) to match `.login-page`'s own
 * always-dark background, independent of the app-wide theme.
 */
export function RagnarokLogo({ accent = resolveLoginAccent() }: { accent?: LoginAccent }) {
  const ringStart = accent === "steel" ? "#8ea0b5" : "#93c5fd";
  const ringEnd = accent === "steel" ? "#3d6fd0" : "#1d4ed8";
  return (
    <svg
      viewBox="0 0 512 512"
      width={56}
      height={56}
      fill="none"
      role="img"
      aria-label="Ragnarok"
    >
      <defs>
        <linearGradient id="ragnarok-login-ring" x1="64" y1="48" x2="448" y2="464" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor={ringStart} />
          <stop offset="50%" stopColor="#3b82f6" />
          <stop offset="100%" stopColor={ringEnd} />
        </linearGradient>
        <radialGradient
          id="ragnarok-login-core"
          cx="0"
          cy="0"
          r="1"
          gradientUnits="userSpaceOnUse"
          gradientTransform="translate(256 256) rotate(90) scale(220)"
        >
          <stop offset="0%" stopColor="#161b24" />
          <stop offset="100%" stopColor="#0a0c11" />
        </radialGradient>
        <filter id="ragnarok-login-glow" x="-30%" y="-30%" width="160%" height="160%">
          <feGaussianBlur stdDeviation="10" result="blur" />
          <feMerge>
            <feMergeNode in="blur" />
            <feMergeNode in="SourceGraphic" />
          </feMerge>
        </filter>
      </defs>
      <circle cx="256" cy="256" r="240" fill="url(#ragnarok-login-core)" />
      <circle cx="256" cy="256" r="240" stroke="url(#ragnarok-login-ring)" strokeWidth="6" opacity={0.85} />
      <circle cx="256" cy="256" r="208" stroke="url(#ragnarok-login-ring)" strokeWidth="1.5" opacity={0.25} />
      <path
        d="M120 160 A136 136 0 0 1 392 160"
        stroke="url(#ragnarok-login-ring)"
        strokeWidth="3"
        strokeLinecap="round"
        opacity={0.35}
      />
      <g
        filter="url(#ragnarok-login-glow)"
        transform="translate(166 166) scale(7.5)"
        stroke="url(#ragnarok-login-ring)"
        strokeWidth="1.6"
        strokeLinecap="round"
        strokeLinejoin="round"
        fill="none"
      >
        <rect width="20" height="8" x="2" y="2" rx="2" ry="2" />
        <rect width="20" height="8" x="2" y="14" rx="2" ry="2" />
        <line x1="6" x2="6.01" y1="6" y2="6" />
        <line x1="6" x2="6.01" y1="18" y2="18" />
      </g>
    </svg>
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
      showSkipToContent={showSkipToContent}
      skipToContentLabel={t("login.skipToForm")}
      {...rest}
    />
  );
}
