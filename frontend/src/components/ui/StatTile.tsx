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
  default: "text-[var(--ed-ink)]",
  success: "text-[var(--ed-success)]",
  warning: "text-[var(--ed-warning)]",
  danger: "text-[var(--ed-danger)]",
  info: "text-[var(--ed-info)]",
};

/** Large editorial number + quiet label. */
export default function StatTile({
  label,
  value,
  hint,
  icon: Icon,
  tone = "default",
}: Props) {
  return (
    <div className="py-2">
      <div className="flex items-baseline justify-between gap-2">
        <p className={`ed-stat-value ${toneClasses[tone]}`}>{value}</p>
        {Icon && <Icon className={`h-5 w-5 shrink-0 ${toneClasses[tone]} opacity-70`} />}
      </div>
      <p className="ed-stat-label">{label}</p>
      {hint && <p className="mt-1 text-xs text-[var(--ed-ink-tertiary)]">{hint}</p>}
    </div>
  );
}
