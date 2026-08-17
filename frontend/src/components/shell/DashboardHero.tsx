// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Link, useLocation } from "react-router-dom";
import { Brain, Lock, Plus, RefreshCw, Server } from "lucide-react";
import { findNavGroup } from "@/utils/navGroups";
import LastUpdated from "@/components/ui/LastUpdated";

type Props = {
  username?: string;
  healthSummary: string;
  healthScore: number;
  onRefresh?: () => void;
  refreshing?: boolean;
  canWriteVm?: boolean;
  lastUpdatedAt?: number | null;
  pollError?: unknown;
};

export default function DashboardHero({
  username,
  healthSummary,
  healthScore,
  onRefresh,
  refreshing,
  canWriteVm,
  lastUpdatedAt,
  pollError,
}: Props) {
  const greeting = username ? `Welcome back, ${username}` : "Command center";
  const { pathname } = useLocation();
  const group = findNavGroup(pathname);
  const sectionClass = group ? `section-${group.sectionId}` : "";

  return (
    <section
      className={`overview-section-shell command-hero mb-6 ${sectionClass}`}
      data-testid="command-hero"
    >
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="min-w-0 flex-1">
          <p className="command-kicker">Operations briefing</p>
          <h1 className="command-title">{greeting}</h1>
          <p className="command-copy">{healthSummary}</p>
          <div className="command-actions">
            {canWriteVm ? (
              <Link to="/vms/create" className="btn-primary inline-flex items-center gap-2">
                <Plus className="h-4 w-4" />
                Create VM
              </Link>
            ) : null}
            <Link to="/intelligence" className="btn-secondary inline-flex items-center gap-2">
              <Brain className="h-4 w-4" />
              Intelligence
            </Link>
            <Link to="/confidential" className="btn-secondary inline-flex items-center gap-2">
              <Lock className="h-4 w-4" />
              Confidential
            </Link>
            <Link to="/vms" className="btn-secondary inline-flex items-center gap-2">
              <Server className="h-4 w-4" />
              Fleet
            </Link>
          </div>
        </div>
        <div className="flex shrink-0 flex-col items-end gap-2">
          {onRefresh && (
            <button
              type="button"
              onClick={onRefresh}
              disabled={refreshing}
              className="btn-secondary inline-flex items-center gap-2 text-sm"
            >
              <RefreshCw className={`h-4 w-4 ${refreshing ? "animate-spin" : ""}`} />
              Refresh
            </button>
          )}
          {lastUpdatedAt !== undefined && (
            <LastUpdated lastUpdatedAt={lastUpdatedAt} error={pollError} />
          )}
          <div className="context-chip">
            Health score <span className="text-white ml-1">{healthScore}/100</span>
          </div>
        </div>
      </div>
    </section>
  );
}
