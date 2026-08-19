// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { X, Rocket, Check, Circle } from "lucide-react";
import { getClusterMetrics } from "@/services/api";
import { useVmStore } from "@/stores/vm";
import { useOnboardingStore } from "@/stores/onboarding";
import { useClusterStore } from "@/stores/cluster";

export default function OnboardingBanner() {
  const dismissed = useOnboardingStore((s) => s.dismissed);
  const dismiss = useOnboardingStore((s) => s.dismiss);
  const spotlightOpened = useOnboardingStore((s) => s.spotlightOpened);
  const shortcutsViewed = useOnboardingStore((s) => s.shortcutsViewed);
  // Read from the store Layout already populates instead of re-fetching clusters here.
  const hasCluster = useClusterStore((s) => s.clusters.length > 0);
  const [metricsOk, setMetricsOk] = useState<boolean | null>(null);
  const { vms, fetchVms } = useVmStore();

  useEffect(() => {
    if (dismissed) return;
    fetchVms({ per_page: 5 }).catch(() => {});
    getClusterMetrics()
      .then(() => setMetricsOk(true))
      .catch(() => setMetricsOk(false));
  }, [dismissed, fetchVms]);

  const clusterOk = hasCluster && !!metricsOk;

  if (dismissed) return null;

  const steps = [
    { done: !!clusterOk, label: "Cluster connected" },
    { done: vms.length > 0, label: "First VM created" },
    { done: spotlightOpened, label: "Explored ⌘K search" },
    { done: shortcutsViewed, label: "Reviewed keyboard shortcuts" },
  ];
  const completeCount = steps.filter((s) => s.done).length;
  if (completeCount === steps.length) return null;

  return (
    <div className="mb-6 glass-context-banner p-5 relative">
      <button
        type="button"
        onClick={dismiss}
        className="absolute top-3 right-3 p-1 text-slate-500 hover:text-white"
        aria-label="Dismiss onboarding"
      >
        <X className="h-4 w-4" />
      </button>
      <div className="flex items-start gap-4">
        <div className="p-3 rounded-xl bg-primary-500/20">
          <Rocket className="h-6 w-6 text-primary-400" />
        </div>
        <div className="flex-1 min-w-0">
          <h2 className="text-lg font-semibold text-white mb-1">Welcome to Ragnarok</h2>
          <p className="text-sm text-slate-400 mb-4">
            {completeCount}/{steps.length} done — get set up, then explore the essentials.
          </p>
          <ul className="space-y-2">
            {steps.map((s) => (
              <li key={s.label} className="flex items-center gap-2 text-sm">
                {s.done ? (
                  <Check className="h-4 w-4 text-success shrink-0" />
                ) : (
                  <Circle className="h-4 w-4 text-slate-600 shrink-0" />
                )}
                <span className={s.done ? "text-slate-500 line-through" : "text-slate-300"}>
                  {s.label}
                </span>
              </li>
            ))}
          </ul>
          <div className="flex flex-wrap gap-3 mt-4">
            {!clusterOk && (
              <Link to="/platform/clusters" className="btn-secondary text-sm">
                Set up cluster
              </Link>
            )}
            {vms.length === 0 && (
              <Link
                to="/vms/create"
                className="inline-flex items-center gap-2 px-3 py-1.5 text-sm bg-primary-500 hover:bg-primary-600 text-white rounded-lg"
              >
                Create VM
              </Link>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
