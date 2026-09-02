// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import {
  PremiumLoginShell,
  type LoginAccent,
  type PremiumLoginShellProps,
} from "@/components/PremiumLoginShell";
import { LoginStoreNav } from "@/components/auth/LoginStoreNav";
import { useThemeStore } from "@/stores/theme";

export const REMEMBER_USERNAME_KEY = "ragnarok.login.username";
export const REMEMBER_FLAG_KEY = "ragnarok.login.remember";

// eslint-disable-next-line react-refresh/only-export-components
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

// eslint-disable-next-line react-refresh/only-export-components
export function resolveLoginAccent(): LoginAccent {
  const raw = import.meta.env.VITE_LOGIN_ACCENT?.trim().toLowerCase();
  if (raw && LOGIN_ACCENTS.includes(raw as LoginAccent)) {
    return raw as LoginAccent;
  }
  return "blue";
}

export function RagnarokLogo({ accent = resolveLoginAccent() }: { accent?: LoginAccent }) {
  const ringStart = accent === "steel" ? "#8ea0b5" : "#2997ff";
  const ringEnd = accent === "steel" ? "#3d6fd0" : "#0071e3";
  return (
    <svg
      viewBox="0 0 512 512"
      width={40}
      height={40}
      fill="none"
      role="img"
      aria-label="Ragnarok"
    >
      <defs>
        <linearGradient id="ragnarok-login-ring" x1="64" y1="48" x2="448" y2="464" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor={ringStart} />
          <stop offset="100%" stopColor={ringEnd} />
        </linearGradient>
      </defs>
      <circle cx="256" cy="256" r="240" fill="#1d1d1f" />
      <circle cx="256" cy="256" r="240" stroke="url(#ragnarok-login-ring)" strokeWidth="6" opacity={0.9} />
      <g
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
  | "productWordmark"
  | "productSubtitle"
  | "heroTitle"
  | "heroHeadline"
  | "heroSubheadline"
  | "pills"
  | "features"
  | "footer"
  | "themeSwitcher"
  | "pageThemeClass"
  | "chapterNote"
> & {
  showFeatures?: boolean;
  showSkipToContent?: boolean;
  heroCta?: ReactNode;
  /** Reveal the parchment credentials chapter (default false — hero-only first viewport). */
  showSignInChapter?: boolean;
  /** Called when the hero primary CTA should open sign-in (parent controls chapter). */
  onOpenSignIn?: () => void;
};

export function RagnarokAuthShell({
  showSkipToContent = true,
  heroCta,
  showSignInChapter = false,
  onOpenSignIn,
  ...rest
}: RagnarokAuthShellProps) {
  const { t } = useTranslation();
  const setTheme = useThemeStore((s) => s.setTheme);
  const resolvedPanelTitle = rest.panelTitle ?? t("login.welcomeBack", { defaultValue: "Sign in" });

  useEffect(() => {
    const stored = useThemeStore.getState().theme;
    setTheme(stored);
  }, [setTheme]);

  useEffect(() => {
    const host = typeof window !== "undefined" ? window.location.hostname : "";
    document.title = host
      ? `Sign in · Ragnarok · ${host}`
      : `${resolvedPanelTitle} · Ragnarok`;
    return () => {
      document.title = "Ragnarok";
    };
  }, [resolvedPanelTitle]);

  useEffect(() => {
    const meta = document.createElement("meta");
    meta.name = "robots";
    meta.content = "noindex, nofollow";
    document.head.appendChild(meta);
    return () => {
      meta.remove();
    };
  }, []);

  const openSignIn = () => {
    onOpenSignIn?.();
    // Chapter may mount on the next paint when parent flips showSignInChapter.
    requestAnimationFrame(() => {
      requestAnimationFrame(() => {
        document.getElementById("login-sign-in")?.scrollIntoView({ behavior: "smooth", block: "start" });
      });
    });
  };

  const defaultCta = (
    <>
      <a
        href="#login-sign-in"
        className="login-cta-primary"
        onClick={(e) => {
          e.preventDefault();
          openSignIn();
        }}
      >
        {t("auth.loginButton", { defaultValue: "Sign in" })}
      </a>
      <a
        href="https://zyvor.dev/docs/ragnarok"
        className="login-cta-secondary"
        target="_blank"
        rel="noopener noreferrer"
      >
        {t("login.learnMore", { defaultValue: "Learn more" })}
      </a>
    </>
  );

  return (
    <PremiumLoginShell
      accent={resolveLoginAccent()}
      productName="Ragnarok"
      productWordmark="Ragnarok"
      heroTitle={t("login.heroStoreTitle", { defaultValue: "Sign in to Ragnarok." })}
      heroSubheadline={t("login.heroStoreLede", {
        defaultValue:
          typeof window !== "undefined" && window.location.hostname
            ? `Confidential computing on ${window.location.hostname}. Confirm the machine below, then sign in.`
            : "Confidential computing control plane. Confirm the destination, then sign in.",
      })}
      heroCta={heroCta ?? defaultCta}
      chapterNote={t("login.chapterNote", {
        defaultValue: "Confidential computing · sign in to continue",
      })}
      panelTitle={resolvedPanelTitle}
      themeSwitcher={<LoginStoreNav onSignIn={onOpenSignIn ? openSignIn : undefined} />}
      showSkipToContent={showSkipToContent}
      showSignInChapter={showSignInChapter}
      {...rest}
    />
  );
}
