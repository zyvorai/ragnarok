// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ReactNode } from "react";

type Props = {
  title: string;
  description?: string;
  /** Quiet label above title. */
  sectionLabel?: string;
  /** @deprecated unused */
  icon?: ReactNode;
  badge?: ReactNode;
  actions?: ReactNode;
  children: ReactNode;
  className?: string;
  id?: string;
  /** Band surface — muted parchment or default white. */
  variant?: "default" | "muted" | "slab";
};

/** AirPods section band + workbench — one job per section, interactive UI inside. */
export default function SectionCard({
  title,
  description,
  sectionLabel,
  badge,
  actions,
  children,
  className = "",
  id,
  variant = "muted",
}: Props) {
  const variantClass =
    variant === "default" ? "" : variant === "slab" ? "ed-band--slab" : "ed-band--muted";

  return (
    <section id={id} className={`ed-band ${variantClass} ed-reveal ${className}`}>
      <div className="ed-wrap">
        <div className="ed-band-head">
          {sectionLabel ? <p className="ed-stat-label mb-2">{sectionLabel}</p> : null}
          <div className="flex flex-wrap items-center justify-center gap-2">
            <h2 className="ed-section-title">{title}</h2>
            {badge}
          </div>
          {description ? <p className="ed-section-lede">{description}</p> : null}
          {actions ? (
            <div className="mt-4 flex flex-wrap justify-center gap-3">{actions}</div>
          ) : null}
        </div>
        <div className="ed-workbench p-5 sm:p-6">{children}</div>
      </div>
    </section>
  );
}
