// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ReactNode } from "react";

type Props = {
  title: string;
  description?: string;
  /** Quiet label above title. */
  sectionLabel?: string;
  icon?: ReactNode;
  badge?: ReactNode;
  actions?: ReactNode;
  children: ReactNode;
  className?: string;
};

/** Editorial section — band header + workbench content. */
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
    <section className={`ed-workbench p-5 sm:p-6 ${className}`}>
      <div className="mb-5 flex flex-wrap items-start justify-between gap-3">
        <div className="min-w-0">
          {sectionLabel && <p className="ed-stat-label mb-1">{sectionLabel}</p>}
          <div className="flex flex-wrap items-center gap-2">
            {icon && <span className="text-[var(--ed-accent)]">{icon}</span>}
            <h2 className="ed-section-title !text-xl sm:!text-2xl">{title}</h2>
            {badge}
          </div>
          {description && <p className="ed-section-lede !mt-2 !text-base">{description}</p>}
        </div>
        {actions && <div className="flex shrink-0 items-center gap-2">{actions}</div>}
      </div>
      {children}
    </section>
  );
}
