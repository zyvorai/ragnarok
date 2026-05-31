// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { LucideIcon } from "lucide-react";

type Props = {
  label: string;
  value: string | number;
  hint?: string;
  icon?: LucideIcon;
  tone?: "default" | "success" | "warning" | "danger" | "info";
};

const toneClasses = {
  default: "text-white",
  success: "text-success",
  warning: "text-warning",
  danger: "text-danger",
  info: "text-primary-300",
};

const accentMap = {
  default: "glass-metric-accent-muted",
  success: "glass-metric-accent-emerald",
  warning: "glass-metric-accent-amber",
  danger: "glass-metric-accent-amber",
  info: "glass-metric-accent-blue",
};

/** Aether glass-metric-card stat tile. */
export default function StatTile({
  label,
  value,
  hint,
  icon: Icon,
  tone = "default",
}: Props) {
  return (
    <div className={`glass-metric-card p-4 ${accentMap[tone]}`}>
      <div className="glass-metric-shine" aria-hidden />
      <div className="relative flex items-start justify-between gap-2">
        <p className="text-[10px] font-semibold uppercase tracking-[0.18em] text-slate-500">
          {label}
        </p>
        {Icon && (
          <div className="glass-metric-icon-wrap">
            <Icon className={`h-4 w-4 ${toneClasses[tone]}`} />
          </div>
        )}
      </div>
      <p className={`relative mt-2 text-2xl font-semibold tracking-tight ${toneClasses[tone]}`}>
        {value}
      </p>
      {hint && <p className="relative mt-1 text-xs text-slate-400">{hint}</p>}
      <div className="premium-divider relative mt-3 opacity-70" />
    </div>
  );
}
