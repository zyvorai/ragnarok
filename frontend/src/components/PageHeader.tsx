// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ReactNode } from "react";
import { RefreshCw } from "lucide-react";

type Props = {
  title: string;
  subtitle?: ReactNode;
  icon?: ReactNode;
  onRefresh?: () => void;
  refreshing?: boolean;
  actions?: ReactNode;
  /** Quiet brand line above the title (defaults to Ragnarok). */
  brand?: string;
};

/** Editorial page chrome for secondary routes — hero band + actions. */
export default function PageHeader({
  title,
  subtitle,
  icon,
  onRefresh,
  refreshing,
  actions,
  brand = "Ragnarok",
}: Props) {
  return (
    <header className="ed-hero ed-hero--left !min-h-0 !py-10 sm:!py-14 mb-2">
      <div className="ed-wrap">
        <p className="ed-hero-brand ed-animate-hero">{brand}</p>
        <h1 className="ed-hero-title !text-[clamp(1.75rem,4vw,2.75rem)] ed-animate-hero-delay flex items-center gap-3">
          {icon && <span className="text-[var(--ed-accent)] hidden sm:inline">{icon}</span>}
          <span>{title}</span>
        </h1>
        {subtitle && <p className="ed-hero-lede ed-animate-hero-delay-2">{subtitle}</p>}
        {(onRefresh || actions) && (
          <div className="ed-hero-actions ed-animate-hero-delay-2">
            {actions}
            {onRefresh && (
              <button
                type="button"
                onClick={onRefresh}
                disabled={refreshing}
                className="ed-learn-more disabled:opacity-50"
                aria-label="Refresh"
              >
                <RefreshCw className={`h-4 w-4 inline ${refreshing ? "animate-spin" : ""}`} />
                <span className="ml-1">Refresh</span>
              </button>
            )}
          </div>
        )}
      </div>
    </header>
  );
}
