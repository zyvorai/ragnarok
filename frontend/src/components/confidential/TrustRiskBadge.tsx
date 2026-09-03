// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

export type TrustRiskLevel = "low" | "medium" | "high" | "critical";

const styles: Record<TrustRiskLevel, { color: string; bgPct: number; borderPct: number }> = {
  low: { color: "var(--ed-success)", bgPct: 12, borderPct: 35 },
  medium: { color: "var(--ed-warning)", bgPct: 12, borderPct: 35 },
  high: { color: "var(--ed-danger)", bgPct: 10, borderPct: 30 },
  critical: { color: "var(--ed-danger)", bgPct: 18, borderPct: 50 },
};

interface Props {
  level: TrustRiskLevel;
  summary?: string;
  compact?: boolean;
}

export default function TrustRiskBadge({ level, summary, compact }: Props) {
  const { color, bgPct, borderPct } = styles[level];
  return (
    <span
      className="inline-flex flex-col gap-0.5 px-2 py-1 rounded-md border text-xs font-medium uppercase tracking-wide"
      style={{
        color,
        background: `color-mix(in srgb, ${color} ${bgPct}%, transparent)`,
        borderColor: `color-mix(in srgb, ${color} ${borderPct}%, transparent)`,
      }}
      title={summary}
    >
      <span>{level} risk</span>
      {!compact && summary && (
        <span className="normal-case tracking-normal font-normal text-[11px] opacity-90">
          {summary}
        </span>
      )}
    </span>
  );
}

// eslint-disable-next-line react-refresh/only-export-components -- module also exports the TrustRiskBadge component; not worth splitting for HMR granularity.
export function compositeToRisk(
  composite: number,
  attestationScore: number,
): { level: TrustRiskLevel; summary: string } {
  if (attestationScore < 0.5) {
    return {
      level: "critical",
      summary: "Attestation not passed",
    };
  }
  if (composite >= 0.85) {
    return { level: "low", summary: "Trust posture healthy" };
  }
  if (composite >= 0.65) {
    return { level: "medium", summary: "Review policy and measured boot" };
  }
  return { level: "high", summary: "Below enterprise trust threshold" };
}
