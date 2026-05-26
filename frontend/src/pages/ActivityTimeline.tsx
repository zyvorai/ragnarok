// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect } from "react";
import { Clock, User, Server, HardDrive, Puzzle, RefreshCw } from "lucide-react";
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
    } catch { /* */ }
    finally { setLoading(false); }
  };

  useEffect(() => { load(); }, []);

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-2xl font-bold text-white">Activity Timeline</h2>
          <p className="text-sm text-slate-400 mt-1">{total} total events</p>
        </div>
        <button onClick={load} disabled={loading} className="flex items-center gap-2 px-4 py-2 bg-surface-50 text-slate-300 rounded-lg text-sm hover:bg-surface-100 transition-colors">
          <RefreshCw className={`w-4 h-4 ${loading ? "animate-spin" : ""}`} /> Refresh
        </button>
      </div>

      <div className="relative">
        <div className="absolute left-6 top-0 bottom-0 w-px bg-primary-700/20" />
        <div className="space-y-4">
          {entries.map((entry) => {
            const Icon = actionIcons[entry.resource_type] || Clock;
            const isSuccess = entry.status_code >= 200 && entry.status_code < 400;
            return (
              <div key={entry.id} className="relative flex gap-4 pl-12">
                <div className={`absolute left-4 w-5 h-5 rounded-full flex items-center justify-center ${isSuccess ? "bg-green-500/20 text-green-400" : "bg-red-500/20 text-red-400"}`}>
                  <Icon className="w-3 h-3" />
                </div>
                <div className="flex-1 bg-surface-100 border border-primary-700/20 rounded-lg p-3">
                  <div className="flex items-center justify-between">
                    <div className="flex items-center gap-2">
                      <span className="text-sm font-medium text-white">{entry.action}</span>
                      <span className="text-xs text-slate-500">{entry.resource_type}/{entry.resource_id}</span>
                    </div>
                    <span className={`text-xs px-2 py-0.5 rounded ${isSuccess ? "bg-green-500/10 text-green-400" : "bg-red-500/10 text-red-400"}`}>
                      {entry.status_code}
                    </span>
                  </div>
                  <div className="flex items-center gap-3 mt-1 text-xs text-slate-500">
                    <span>{entry.username}</span>
                    <span>{entry.method} {entry.path}</span>
                    <span>{new Date(entry.timestamp).toLocaleString()}</span>
                  </div>
                </div>
              </div>
            );
          })}
        </div>
      </div>

      {entries.length === 0 && !loading && (
        <div className="text-center py-16">
          <Clock className="w-12 h-12 text-slate-600 mx-auto mb-4" />
          <p className="text-slate-400">No activity recorded yet</p>
        </div>
      )}
    </div>
  );
}
