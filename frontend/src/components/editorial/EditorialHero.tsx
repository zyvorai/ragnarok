// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ReactNode } from "react";
import { Link } from "react-router-dom";

type Cta =
  | { label: string; to: string; variant?: "primary" | "secondary" | "learn" }
  | { label: string; onClick: () => void; variant?: "primary" | "secondary" | "learn" };

type Props = {
  brand?: string;
  title: string;
  lede?: ReactNode;
  actions?: Cta[];
  align?: "center" | "left";
  variant?: "default" | "slab";
  children?: ReactNode;
};

function CtaButton({ cta }: { cta: Cta }) {
  const variant = cta.variant ?? "primary";
  const className =
    variant === "primary"
      ? "ed-btn-primary"
      : variant === "learn"
        ? "ed-learn-more"
        : "ed-btn-secondary";

  if ("to" in cta) {
    return (
      <Link to={cta.to} className={className}>
        {cta.label}
      </Link>
    );
  }
  return (
    <button type="button" onClick={cta.onClick} className={className}>
      {cta.label}
    </button>
  );
}

/** Full-bleed editorial hero — brand, one headline, one lede, CTA pair. */
export default function EditorialHero({
  brand = "Ragnarok",
  title,
  lede,
  actions,
  align = "center",
  variant = "default",
  children,
}: Props) {
  const alignClass = align === "left" ? "ed-hero--left" : "";
  const slabClass = variant === "slab" ? "ed-hero--slab" : "";

  return (
    <header className={`ed-hero ${alignClass} ${slabClass}`} data-testid="editorial-hero">
      <div className={`ed-wrap ${align === "center" ? "ed-wrap--narrow" : ""}`}>
        <p className="ed-hero-brand ed-animate-hero">{brand}</p>
        <h1 className="ed-hero-title ed-animate-hero-delay">{title}</h1>
        {lede && <p className="ed-hero-lede ed-animate-hero-delay-2">{lede}</p>}
        {actions && actions.length > 0 && (
          <div className="ed-hero-actions ed-animate-hero-delay-2">
            {actions.map((cta) => (
              <CtaButton key={cta.label} cta={cta} />
            ))}
          </div>
        )}
        {children}
      </div>
    </header>
  );
}
