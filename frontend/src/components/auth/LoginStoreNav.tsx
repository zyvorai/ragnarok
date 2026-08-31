// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

/**
 * Apple Store–style sticky product menu on the login hero.
 */
import ThemePicker from "@/components/ThemePicker";

const PRODUCT_LINKS = [
  { label: "Overview", href: "https://zyvor.dev/ragnarok#overview" },
  { label: "Confidential", href: "https://zyvor.dev/ragnarok#confidential" },
  { label: "Ephemera", href: "https://zyvor.dev/ragnarok#ephemera" },
  { label: "Intelligence", href: "https://zyvor.dev/ragnarok#intelligence" },
  { label: "Docs", href: "https://zyvor.dev/docs/ragnarok" },
] as const;

type LoginStoreNavProps = {
  onSignIn?: () => void;
};

export function LoginStoreNav({ onSignIn }: LoginStoreNavProps) {
  return (
    <nav className="login-store-nav" aria-label="Ragnarok">
      <div className="login-store-nav-inner">
        <a className="login-store-nav-brand" href="#top" onClick={(e) => e.preventDefault()}>
          Ragnarok
        </a>

        <div className="login-store-nav-links">
          {PRODUCT_LINKS.map((link) => (
            <a
              key={link.href}
              className="login-store-nav-link"
              href={link.href}
              target="_blank"
              rel="noopener noreferrer"
            >
              {link.label}
            </a>
          ))}
        </div>

        <div className="login-store-nav-utils">
          <ThemePicker />
          {onSignIn ? (
            <button type="button" className="login-store-nav-cta" onClick={onSignIn}>
              Sign in
            </button>
          ) : (
            <a href="#login-sign-in" className="login-store-nav-cta">
              Sign in
            </a>
          )}
        </div>
      </div>
    </nav>
  );
}
