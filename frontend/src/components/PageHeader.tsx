// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ReactNode } from "react";
import { RefreshCw } from "lucide-react";
import { useLocation } from "react-router-dom";
import { findNavGroup } from "@/utils/navGroups";

type Props = {
  title: string;
  subtitle?: ReactNode;
  icon?: ReactNode;
  onRefresh?: () => void;
  refreshing?: boolean;
  actions?: ReactNode;
};

/** Standard page title row — Aether overview-section-shell header. */
export default function PageHeader({
  title,
  subtitle,
  icon,
  onRefresh,
  refreshing,
  actions,
}: Props) {
  const { pathname } = useLocation();
  const group = findNavGroup(pathname);

  return (
    <section className="overview-section-shell mb-6 p-5 sm:p-6">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="overview-section-header mb-0 min-w-0">
          {group && pathname !== "/" && (
            <p className="section-label">{group.label}</p>
          )}
          <h1 className="section-title flex items-center gap-3 !text-2xl">
            {icon && <span className="text-aether">{icon}</span>}
            <span className="bg-gradient-to-r from-white via-sky-100 to-violet-200 bg-clip-text text-transparent">
              {title}
            </span>
          </h1>
          {subtitle && <p className="section-subtitle max-w-2xl">{subtitle}</p>}
        </div>
        <div className="flex shrink-0 items-center gap-2">
          {onRefresh && (
            <button
              type="button"
              onClick={onRefresh}
              disabled={refreshing}
              className="interactive-lift inline-flex items-center gap-2 rounded-xl border border-aether/20 bg-aether/10 px-3 py-2 text-sm font-medium text-aether transition hover:bg-aether/15 disabled:opacity-50"
              aria-label="Refresh"
            >
              <RefreshCw className={`h-4 w-4 ${refreshing ? "animate-spin" : ""}`} />
              <span className="hidden sm:inline">Refresh</span>
            </button>
          )}
          {actions}
        </div>
      </div>
    </section>
  );
}
