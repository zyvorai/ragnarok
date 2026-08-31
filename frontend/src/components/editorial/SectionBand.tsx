// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ReactNode } from "react";

type Props = {
  title?: string;
  lede?: ReactNode;
  align?: "center" | "left";
  variant?: "default" | "muted" | "slab";
  actions?: ReactNode;
  children: ReactNode;
  id?: string;
  className?: string;
};

/** Full-bleed section band — one job, one headline, content. */
export default function SectionBand({
  title,
  lede,
  align = "center",
  variant = "default",
  actions,
  children,
  id,
  className = "",
}: Props) {
  const variantClass =
    variant === "muted" ? "ed-band--muted" : variant === "slab" ? "ed-band--slab" : "";

  return (
    <section id={id} className={`ed-band ${variantClass} ed-reveal ${className}`}>
      <div className="ed-wrap">
        {(title || lede || actions) && (
          <div className={`ed-band-head ${align === "left" ? "ed-band-head--left" : ""}`}>
            {title && <h2 className="ed-section-title">{title}</h2>}
            {lede && <p className="ed-section-lede">{lede}</p>}
            {actions && <div className="mt-4 flex flex-wrap justify-center gap-3">{actions}</div>}
          </div>
        )}
        {children}
      </div>
    </section>
  );
}
