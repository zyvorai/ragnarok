// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { LucideIcon } from "lucide-react";

interface EmptyStateProps {
  icon: LucideIcon;
  title: string;
  description: string;
  action?: React.ReactNode;
  /** When set, renders a secondary "Clear filters" button below `action`. */
  onClearFilters?: () => void;
  clearFiltersLabel?: string;
}

export default function EmptyState({
  icon: Icon,
  title,
  description,
  action,
  onClearFilters,
  clearFiltersLabel = "Clear filters",
}: EmptyStateProps) {
  return (
    <div className="empty-state-surface flex flex-col items-center justify-center py-16 px-6 text-center rounded-xl animate-fade-in">
      <div className="w-14 h-14 rounded-2xl bg-slate-800/50 border border-slate-700/50 flex items-center justify-center mb-4">
        <Icon className="h-7 w-7 text-primary-400/80" />
      </div>
      <h3 className="text-lg font-semibold text-white mb-2">{title}</h3>
      <p className="text-sm text-slate-400 max-w-md mb-6">{description}</p>
      {action}
      {onClearFilters && (
        <button type="button" onClick={onClearFilters} className="btn-secondary mt-3 text-sm">
          {clearFiltersLabel}
        </button>
      )}
    </div>
  );
}
