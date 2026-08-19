// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useCallback } from "react";
import { getVmEvents } from "@/services/api";
import { usePolling } from "@/hooks/usePolling";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import ErrorAlert from "@/components/ui/ErrorAlert";
import type { K8sEvent } from "@/types";

interface Props {
  vmId: string;
}

export default function VmEventsTab({ vmId }: Props) {
  const [events, setEvents] = useState<K8sEvent[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const fetchEvents = useCallback(async () => {
    try {
      const data = await getVmEvents(vmId);
      setEvents(data);
      setError(null);
    } catch {
      setError("Failed to load events");
    } finally {
      setLoading(false);
    }
  }, [vmId]);

  // usePolling already fetches immediately on mount -- no separate effect needed.
  usePolling(fetchEvents, 30000);

  if (loading) return <LoadingSpinner message="Loading events..." />;
  if (error) return <ErrorAlert message={error} onDismiss={() => setError(null)} />;

  return (
    <div className="dash-card rounded-lg overflow-hidden">
      <div className="px-4 py-3 border-b border-primary-700/20 flex items-center justify-between">
        <h3 className="text-sm font-medium text-white">
          Events Timeline
        </h3>
        <span className="text-xs text-slate-500">{events.length} events</span>
      </div>

      {events.length === 0 ? (
        <p className="p-6 text-center text-slate-500 text-sm">
          No events found for this VM
        </p>
      ) : (
        <div className="divide-y divide-primary-700/10 max-h-[600px] overflow-y-auto">
          {events.map((event, i) => (
            <div
              key={`${event.name}-${i}`}
              className="px-4 py-3 flex items-start gap-3 hover:bg-slate-700/50 transition-colors"
            >
              <span
                className={`mt-1.5 h-2 w-2 rounded-full flex-shrink-0 ${
                  event.event_type === "Warning"
                    ? "bg-warning"
                    : "bg-success"
                }`}
              />
              <div className="flex-1 min-w-0">
                <div className="flex items-center gap-2 flex-wrap">
                  <span className="text-xs font-medium text-slate-200">
                    {event.reason || "Unknown"}
                  </span>
                  {event.source_component && (
                    <span className="text-[10px] text-slate-600 font-mono">
                      {event.source_component}
                    </span>
                  )}
                  {event.count != null && event.count > 1 && (
                    <span className="text-[10px] px-1.5 py-0.5 rounded bg-slate-800/60 text-slate-500">
                      {event.count}x
                    </span>
                  )}
                  {event.event_type === "Warning" && (
                    <span className="text-[10px] px-1.5 py-0.5 rounded bg-warning/20 text-warning font-medium">
                      Warning
                    </span>
                  )}
                </div>
                <p className="text-sm text-slate-400 mt-0.5 break-words">
                  {event.message}
                </p>
                {event.last_timestamp && (
                  <span className="text-[10px] text-slate-600 font-mono mt-1 block">
                    {new Date(event.last_timestamp).toLocaleString()}
                  </span>
                )}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
