// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ReactNode } from "react";

type Props = {
  title: string;
  description?: string;
  /** Blue uppercase label above title (Aether section-label). */
  sectionLabel?: string;
  icon?: ReactNode;
  badge?: ReactNode;
  actions?: ReactNode;
  children: ReactNode;
  className?: string;
};

/** Aether overview-section-shell wrapper for page sections. */
export default function SectionCard({
  title,
  description,
  sectionLabel,
  icon,
  badge,
  actions,
  children,
  className = "",
}: Props) {
  return (
    <section className={`overview-section-shell p-5 sm:p-6 ${className}`}>
      <div className="mb-4 flex flex-wrap items-start justify-between gap-3">
        <div className="overview-section-header mb-0 min-w-0">
          {sectionLabel && <p className="section-label">{sectionLabel}</p>}
          <div className="mt-1 flex flex-wrap items-center gap-2">
            {icon && <span className="text-aether">{icon}</span>}
            <h2 className="section-title !mt-0">{title}</h2>
            {badge}
          </div>
          {description && <p className="section-subtitle">{description}</p>}
        </div>
        {actions && <div className="flex shrink-0 items-center gap-2">{actions}</div>}
      </div>
      {children}
    </section>
  );
}
