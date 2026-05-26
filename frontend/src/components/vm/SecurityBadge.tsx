// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Shield } from "lucide-react";

interface SecurityBadgeProps {
  score: number;
  compact?: boolean;
}

const getScoreColor = (score: number) => {
  if (score >= 80) return "text-success bg-success/10 border-success/20";
  if (score >= 50) return "text-warning bg-warning/10 border-warning/20";
  return "text-danger bg-danger/10 border-danger/20";
};

export default function SecurityBadge({ score, compact }: SecurityBadgeProps) {
  return (
    <span
      className={`inline-flex items-center gap-1 px-2 py-0.5 text-xs font-medium rounded-full border ${getScoreColor(score)}`}
    >
      <Shield className="h-3 w-3" />
      {compact ? `${Math.round(Math.min(100, Math.max(0, score)))}` : `${Math.round(Math.min(100, Math.max(0, score)))}/100`}
    </span>
  );
}
