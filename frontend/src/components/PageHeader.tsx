// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ReactNode } from "react";
import { RefreshCw } from "lucide-react";

type Props = {
  title: string;
  subtitle?: ReactNode;
  /** @deprecated unused — kept so callers compile */
  icon?: ReactNode;
  onRefresh?: () => void;
  refreshing?: boolean;
  actions?: ReactNode;
  /** Quiet brand line above the title (defaults to Ragnarok). */
  brand?: string;
};

/**
 * AirPods product hero for secondary routes — centered brand, huge title, lede, CTA.
 * Prefer EditorialHero on showcase hubs; this keeps legacy pages on the same grammar.
 */
export default function PageHeader({
  title,
  subtitle,
  onRefresh,
  refreshing,
  actions,
  brand = "Ragnarok",
}: Props) {
  return (
    <header className="ed-hero" data-testid="page-header">
      <div className="ed-wrap ed-wrap--narrow">
        <p className="ed-hero-brand ed-animate-hero">{brand}</p>
        <h1 className="ed-hero-title ed-animate-hero-delay">{title}</h1>
        {subtitle ? <p className="ed-hero-lede ed-animate-hero-delay-2">{subtitle}</p> : null}
        {(onRefresh || actions) && (
          <div className="ed-hero-actions ed-animate-hero-delay-2">
            {actions}
            {onRefresh ? (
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
            ) : null}
          </div>
        )}
      </div>
    </header>
  );
}
