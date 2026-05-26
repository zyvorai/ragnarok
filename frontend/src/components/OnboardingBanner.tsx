// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { X, Rocket, Server, Boxes } from "lucide-react";
import { getClusters, getClusterMetrics } from "@/services/api";
import { useVmStore } from "@/stores/vm";

const STORAGE_KEY = "ragnarok-onboarding-dismissed";

export default function OnboardingBanner() {
  const [dismissed, setDismissed] = useState(() => localStorage.getItem(STORAGE_KEY) === "1");
  const [clusterOk, setClusterOk] = useState<boolean | null>(null);
  const { vms, fetchVms } = useVmStore();

  useEffect(() => {
    if (dismissed) return;
    fetchVms({ per_page: 5 }).catch(() => {});
    Promise.all([
      getClusters().then((c) => c.length > 0).catch(() => false),
      getClusterMetrics().then(() => true).catch(() => false),
    ]).then(([hasCluster, metrics]) => setClusterOk(hasCluster && metrics));
  }, [dismissed, fetchVms]);

  if (dismissed) return null;
  if (clusterOk && vms.length > 0) return null;

  const dismiss = () => {
    localStorage.setItem(STORAGE_KEY, "1");
    setDismissed(true);
  };

  return (
    <div className="mb-6 rounded-xl border border-primary-500/30 bg-gradient-to-r from-primary-900/40 to-surface-100 p-5 relative">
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
            Get your control plane ready in three steps: confirm the cluster, register multi-cluster
            targets if needed, then create your first VM.
          </p>
          <div className="flex flex-wrap gap-3">
            <Link
              to="/platform/clusters"
              className="inline-flex items-center gap-2 px-3 py-1.5 text-sm bg-surface-50 hover:bg-surface-200 text-white rounded-lg border border-primary-700/20"
            >
              <Boxes className="h-4 w-4" /> Clusters
            </Link>
            <Link
              to="/vms/create"
              className="inline-flex items-center gap-2 px-3 py-1.5 text-sm bg-primary-500 hover:bg-primary-600 text-white rounded-lg"
            >
              <Server className="h-4 w-4" /> Create VM
            </Link>
          </div>
        </div>
      </div>
    </div>
  );
}
