// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

/**
 * Apple Store chapter login — full-bleed white hero (brand → title → lede → pill CTAs),
 * optional second chapter for the sign-in form. Matches Zeus OS screenshot layout.
 */
import type { ReactNode } from "react";
import { AlertCircle } from "lucide-react";

export type LoginOrb = {
  size: number;
  top: string;
  left: string;
  delay: string;
  duration: string;
  hue?: "blue" | "violet" | "cyan" | "red" | "amber";
};

export type PremiumLoginFeature = {
  icon: ReactNode;
  title: string;
  description: string;
  tag?: string;
  gradient?: string;
  glow?: string;
  highlight?: boolean;
};

export type PremiumLoginPill = {
  icon?: ReactNode;
  label: string;
  glow?: boolean;
};

export type LoginAccent =
  | "blue"
  | "amber"
  | "orange"
  | "violet"
  | "rose"
  | "cyan"
  | "copper"
  | "steel";

export type PremiumLoginShellProps = {
  accent?: LoginAccent;
  pageThemeClass?: string;
  /** @deprecated unused */
  heroWidth?: "55" | "58";
  themeSwitcher?: ReactNode;
  logo?: ReactNode;
  productName: string;
  productWordmark?: string;
  productSubtitle?: string;
  /** Large Store hero title under the wordmark */
  heroTitle?: ReactNode;
  /** @deprecated prefer heroTitle */
  heroHeadline?: ReactNode;
  heroSubheadline?: ReactNode;
  /** Side-by-side pill CTAs */
  heroCta?: ReactNode;
  /** Quiet note under the CTAs */
  chapterNote?: ReactNode;
  pills?: PremiumLoginPill[];
  features?: PremiumLoginFeature[];
  mobileFeatures?: PremiumLoginFeature[];
  heroFooter?: ReactNode;
  orbs?: LoginOrb[];
  mobileSubtitle?: string;
  panelTitle?: string;
  panelSubtitle?: ReactNode;
  panelHint?: ReactNode;
  footer?: ReactNode;
  formClassName?: string;
  skipToContentLabel?: string;
  showSkipToContent?: boolean;
  /** When true, show the parchment sign-in chapter under the hero (default: hero-only, like Zeus Store) */
  showSignInChapter?: boolean;
  middleChapters?: ReactNode;
  children?: ReactNode;
};

export function PremiumLoginShell({
  pageThemeClass = "",
  themeSwitcher,
  logo,
  productName,
  productWordmark,
  productSubtitle,
  heroTitle,
  heroHeadline,
  heroSubheadline,
  heroCta,
  chapterNote = "Confidential computing · sign in to continue",
  mobileSubtitle,
  panelTitle,
  panelSubtitle,
  panelHint,
  footer,
  formClassName = "",
  skipToContentLabel = "Skip to sign in",
  showSkipToContent = true,
  showSignInChapter = false,
  middleChapters,
  children,
}: PremiumLoginShellProps) {
  const wordmark = (productWordmark ?? productName).trim() || "Ragnarok";
  const title = heroTitle ?? heroHeadline ?? "Designed to operate.";
  const tagline =
    heroSubheadline ??
    productSubtitle ??
    mobileSubtitle ??
    "Phase 0 primitives on a full-bleed desktop canvas. Scroll the chapters.";
  const formHeading =
    panelSubtitle ??
    (panelTitle && panelTitle !== "Sign in" ? panelTitle : "Sign in");

  return (
    <div className={`login-page login-store-page min-h-screen flex flex-col ${pageThemeClass}`.trim()}>
      {themeSwitcher}

      {showSkipToContent && showSignInChapter ? (
        <a href="#login-sign-in" className="login-skip-link">
          {skipToContentLabel}
        </a>
      ) : null}

      <main className="login-store-scroll" aria-label="Sign in">
        <section className="login-chapter login-chapter-hero" aria-label={productName}>
          <div className="login-chapter-inner">
            {logo ? <div className="login-logo inline-flex mb-5">{logo}</div> : null}
            <p className="login-wordmark" aria-label={productName}>
              {wordmark}
            </p>
            <h1 className="login-hero-title">{title}</h1>
            {tagline ? <p className="login-tagline">{tagline}</p> : null}
            {heroCta ? <div className="login-cta">{heroCta}</div> : null}
            {chapterNote ? <p className="login-chapter-note">{chapterNote}</p> : null}
          </div>
        </section>

        {middleChapters}

        {showSignInChapter && children ? (
          <section
            id="login-sign-in"
            className="login-chapter login-chapter-sign-in"
            aria-label="Credentials"
          >
            <div className="login-chapter-inner login-sign-in-inner">
              <p className="login-form-heading">{formHeading}</p>
              <div className={`login-card ${formClassName}`.trim()}>{children}</div>
              {panelHint ? <p className="login-hint">{panelHint}</p> : null}
            </div>
          </section>
        ) : null}
      </main>

      {footer}
    </div>
  );
}

export function LoginError({ message }: { message: string }) {
  return (
    <div
      className="flex items-start gap-2.5 bg-red-50 border border-red-200 rounded-xl p-3 mb-6 login-shake"
      role="alert"
      aria-live="assertive"
    >
      <AlertCircle className="h-4 w-4 text-red-600 shrink-0 mt-0.5" aria-hidden />
      <span className="text-sm text-red-700">{message}</span>
    </div>
  );
}

export function LoginField({
  label,
  id,
  children,
}: {
  label: string;
  id: string;
  children: ReactNode;
}) {
  return (
    <div className="mb-4">
      <label htmlFor={id} className="block text-xs font-medium text-[hsl(240_3%_46%)] mb-1.5">
        {label}
      </label>
      <div className="relative group">{children}</div>
    </div>
  );
}

export function LoginSubmit({
  loading,
  disabled,
  children,
  className = "",
}: {
  loading?: boolean;
  disabled?: boolean;
  children: ReactNode;
  className?: string;
}) {
  return (
    <button
      type="submit"
      disabled={disabled || loading}
      aria-busy={loading || undefined}
      className={`login-btn-primary ${className}`.trim()}
    >
      {children}
    </button>
  );
}

export function LoginRemember({
  checked,
  onChange,
  label = "Remember me on this device",
}: {
  checked: boolean;
  onChange: (checked: boolean) => void;
  label?: string;
}) {
  return (
    <label className="flex items-center gap-2.5 mt-5 cursor-pointer select-none">
      <input
        type="checkbox"
        checked={checked}
        onChange={(e) => onChange(e.target.checked)}
        className="w-4 h-4 rounded-sm border-[hsl(240_5%_84%)] accent-[hsl(211_100%_45%)]"
      />
      <span className="text-sm text-[hsl(240_3%_46%)]">{label}</span>
    </label>
  );
}

export function LoginDivider({ label = "or" }: { label?: string }) {
  return (
    <div className="relative py-3 mt-2 text-center text-xs uppercase tracking-[0.18em] text-[hsl(240_3%_46%)]">
      <span className="relative z-1 px-3 bg-white">{label}</span>
      <div className="absolute inset-x-0 top-1/2 -translate-y-1/2 border-t border-[hsl(240_5%_84%)]" />
    </div>
  );
}

/** @deprecated typo guard — use PremiumLoginShell */
export const PremumLoginShell = PremiumLoginShell;
