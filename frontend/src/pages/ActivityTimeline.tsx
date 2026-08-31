// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect, useMemo } from "react";
import { Activity, CheckCircle, Clock, HardDrive, Puzzle, Server, User, XCircle } from "lucide-react";
import PageHeader from "@/components/PageHeader";
import EditorialPage from "@/components/editorial/EditorialPage";
import SectionCard from "@/components/ui/SectionCard";
import StatTile from "@/components/ui/StatTile";
import PanelCard from "@/components/ui/PanelCard";
import api from "@/services/api";

interface AuditEntry {
  id: string;
  timestamp: string;
  username: string;
  role: string;
  action: string;
  resource_type: string;
  resource_id: string;
  method: string;
  path: string;
  status_code: number;
}

const actionIcons: Record<string, React.ElementType> = {
  vm: Server,
  plugin: Puzzle,
  volume: HardDrive,
  auth: User,
};

export default function ActivityTimeline() {
  const [entries, setEntries] = useState<AuditEntry[]>([]);
  const [loading, setLoading] = useState(true);
  const [total, setTotal] = useState(0);

  const load = async () => {
    setLoading(true);
    try {
      const res = await api.get("/audit?limit=50&offset=0");
      setEntries(res.data.entries);
      setTotal(res.data.total);
    } catch {
      /* ignore */
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void load();
  }, []);

  const successCount = useMemo(
    () => entries.filter((e) => e.status_code >= 200 && e.status_code < 400).length,
    [entries],
  );
  const errorCount = entries.length - successCount;
  const uniqueUsers = useMemo(() => new Set(entries.map((e) => e.username)).size, [entries]);

  return (
    <EditorialPage>
      <PageHeader
        title="Activity Timeline"
        subtitle="Audit trail of API actions and resource changes"
        icon={<Activity className="h-7 w-7" />}
        onRefresh={load}
        refreshing={loading}
      />

      <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
        <StatTile label="Total events" value={total} hint="All-time audit log" icon={Activity} tone="info" />
        <StatTile
          label="Loaded"
          value={entries.length}
          hint="Most recent page"
          icon={Clock}
          tone="default"
        />
        <StatTile
          label="Successful"
          value={successCount}
          hint={`${errorCount} failed in view`}
          icon={CheckCircle}
          tone="success"
        />
        <StatTile
          label="Operators"
          value={uniqueUsers}
          hint="Unique users in view"
          icon={User}
          tone="default"
        />
      </div>

      <SectionCard
        title="Recent activity"
        description="Chronological audit events from the Ragnarok API."
        icon={<Activity className="h-4 w-4" />}
      >
        {entries.length === 0 && !loading ? (
          <div className="flex flex-col items-center py-12 text-center">
            <Clock className="mb-4 h-12 w-12 text-[var(--ed-ink-secondary)]" />
            <p className="text-[var(--ed-ink-secondary)]">No activity recorded yet</p>
          </div>
        ) : (
          <div className="relative">
            <div className="absolute bottom-0 left-6 top-0 w-px bg-primary-700/20" />
            <div className="space-y-4">
              {entries.map((entry) => {
                const Icon = actionIcons[entry.resource_type] || Clock;
                const isSuccess = entry.status_code >= 200 && entry.status_code < 400;
                return (
                  <div key={entry.id} className="relative flex gap-4 pl-12">
                    <div
                      className={`absolute left-4 flex h-5 w-5 items-center justify-center rounded-full ${
                        isSuccess ? "bg-green-500/20 text-green-400" : "bg-red-500/20 text-red-400"
                      }`}
                    >
                      <Icon className="h-3 w-3" />
                    </div>
                    <PanelCard className="flex-1 rounded-xl p-3">
                      <div className="flex items-center justify-between gap-2">
                        <div className="flex min-w-0 items-center gap-2">
                          <span className="text-sm font-medium text-white">{entry.action}</span>
                          <span className="truncate text-xs text-slate-500">
                            {entry.resource_type}/{entry.resource_id}
                          </span>
                        </div>
                        <span
                          className={`shrink-0 rounded px-2 py-0.5 text-xs ${
                            isSuccess
                              ? "bg-green-500/10 text-green-400"
                              : "bg-red-500/10 text-red-400"
                          }`}
                        >
                          {entry.status_code}
                        </span>
                      </div>
                      <div className="mt-1 flex flex-wrap items-center gap-3 text-xs text-slate-500">
                        <span>{entry.username}</span>
                        <span>
                          {entry.method} {entry.path}
                        </span>
                        <span>{new Date(entry.timestamp).toLocaleString()}</span>
                      </div>
                    </PanelCard>
                  </div>
                );
              })}
            </div>
          </div>
        )}

        {errorCount > 0 && (
          <p className="mt-4 inline-flex items-center gap-1 text-xs text-slate-500">
            <XCircle className="h-3 w-3 text-red-400" />
            {errorCount} non-success response{errorCount !== 1 ? "s" : ""} in the current view
          </p>
        )}
      </SectionCard>
    </EditorialPage>
  );
}
