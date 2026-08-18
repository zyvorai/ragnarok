// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { listSessions, revokeSession, type SessionRecord } from "@/services/api";
import { useToastStore } from "@/stores/toast";
import { useConfirm } from "@/hooks/useConfirm";

export default function SessionsPanel() {
  const addToast = useToastStore((s) => s.addToast);
  const { confirm, confirmDialog } = useConfirm();
  const [sessions, setSessions] = useState<SessionRecord[]>([]);
  const [loading, setLoading] = useState(true);

  const load = () => {
    setLoading(true);
    listSessions()
      .then(setSessions)
      .catch(() => addToast("Failed to load sessions", "error"))
      .finally(() => setLoading(false));
  };

  useEffect(() => {
    load();
    // Mount-once fetch; `load` is redefined every render, so including it would loop.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const revoke = async (id: string) => {
    try {
      await revokeSession({ session_id: id });
      addToast("Session revoked", "success");
      load();
    } catch {
      addToast("Failed to revoke session", "error");
    }
  };

  const revokeAll = async () => {
    if (!(await confirm("Revoke all other sessions?"))) return;
    try {
      await revokeSession({ revoke_all: true });
      addToast("All sessions revoked", "success");
      load();
    } catch {
      addToast("Failed to revoke sessions", "error");
    }
  };

  return (
    <div className="space-y-3 text-sm">
      <p className="text-slate-400">
        Active refresh-token sessions. Revoking forces re-login on that device.
      </p>
      <button
        type="button"
        onClick={() => void revokeAll()}
        className="text-xs text-red-400 hover:text-red-300"
      >
        Revoke all sessions
      </button>
      {loading ? (
        <p className="text-slate-500">Loading…</p>
      ) : sessions.length === 0 ? (
        <p className="text-slate-500">No sessions recorded yet (sign in again to create one).</p>
      ) : (
        <ul className="divide-y divide-primary-700/10 border border-primary-700/20 rounded-lg">
          {sessions.map((s) => (
            <li key={s.id} className="flex flex-wrap justify-between gap-2 px-3 py-2">
              <div>
                <p className="text-slate-300 font-mono text-xs">{s.id.slice(0, 8)}…</p>
                <p className="text-xs text-slate-500">
                  {s.client_ip || "unknown IP"} · {s.created_at}
                  {s.revoked_at ? " · revoked" : ""}
                </p>
              </div>
              {!s.revoked_at && (
                <button
                  type="button"
                  onClick={() => void revoke(s.id)}
                  className="text-xs text-red-400 hover:text-red-300"
                >
                  Revoke
                </button>
              )}
            </li>
          ))}
        </ul>
      )}
      {confirmDialog}
    </div>
  );
}
