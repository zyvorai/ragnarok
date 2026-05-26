// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

/** Shown when Prometheus metrics are unavailable or not configured. */
export default function PrometheusHint({ reason }: { reason?: string }) {
  return (
    <div
      className="rounded-lg border border-primary-700/20 bg-surface-100/50 p-4 text-sm text-slate-400"
      role="status"
    >
      <p className="font-medium text-slate-300 mb-1">Prometheus not available</p>
      <p>
        {reason ??
          "Set PROMETHEUS_URL on the API server (or configure it in Settings) to enable cluster and per-VM metrics. Until then, charts may be empty or show estimates only."}
      </p>
    </div>
  );
}
