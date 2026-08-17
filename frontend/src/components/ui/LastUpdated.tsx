// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";

interface LastUpdatedProps {
  lastUpdatedAt: number | null;
  error?: unknown;
  className?: string;
}

function formatAgo(ts: number, now: number): string {
  const s = Math.max(0, Math.floor((now - ts) / 1000));
  if (s < 5) return "just now";
  if (s < 60) return `${s}s ago`;
  const m = Math.floor(s / 60);
  if (m < 60) return `${m}m ago`;
  const h = Math.floor(m / 60);
  return `${h}h ago`;
}

/** Pairs with usePolling's returned { lastUpdatedAt, error } -- makes
 * background-refresh failures visible instead of silent. */
export default function LastUpdated({ lastUpdatedAt, error, className = "" }: LastUpdatedProps) {
  const [now, setNow] = useState(() => Date.now());

  useEffect(() => {
    const id = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(id);
  }, []);

  if (!lastUpdatedAt && !error) return null;

  return (
    <span className={`inline-flex items-center gap-1.5 text-xs text-slate-500 ${className}`}>
      {Boolean(error) && (
        <span
          className="h-1.5 w-1.5 rounded-full bg-danger shrink-0"
          title="Last refresh failed -- showing the most recent data that loaded successfully"
        />
      )}
      {lastUpdatedAt ? `Updated ${formatAgo(lastUpdatedAt, now)}` : "Update failed"}
    </span>
  );
}
