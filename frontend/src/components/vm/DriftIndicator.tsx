// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect } from "react";
import { GitCompare } from "lucide-react";
import { getVmDrift } from "@/services/api";

interface DriftIndicatorProps {
  vmId: string;
}

export default function DriftIndicator({ vmId }: DriftIndicatorProps) {
  const [hasDrift, setHasDrift] = useState(false);

  useEffect(() => {
    let cancelled = false;
    getVmDrift(vmId)
      .then((report) => {
        if (!cancelled) setHasDrift(report.has_drift);
      })
      .catch(() => {
        // Silently ignore -- drift indicator is non-critical
      });
    return () => {
      cancelled = true;
    };
  }, [vmId]);

  if (!hasDrift) return null;

  return (
    <span className="flex items-center gap-1 px-2 py-0.5 bg-warning/10 text-warning text-xs rounded-full border border-warning/20">
      <GitCompare className="h-3 w-3" />
      Drift
    </span>
  );
}
