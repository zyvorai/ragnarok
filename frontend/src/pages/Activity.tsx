// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import PageHeader from "@/components/PageHeader";
import EditorialPage from "@/components/editorial/EditorialPage";
import SectionCard from "@/components/ui/SectionCard";
import { getAuditLog } from "@/services/api";
import { TABLE_TH_CLASS } from "@/utils/formClasses";
import type { AuditEntry } from "@/types/kata";

export default function Activity() {
  const [entries, setEntries] = useState<AuditEntry[]>([]);

  const load = useCallback(() => {
    getAuditLog()
      .then((r) => setEntries(r.entries))
      .catch(() => undefined);
  }, []);
  useEffect(load, [load]);

  return (
    <EditorialPage>
      <PageHeader title="Activity" subtitle="Changes made through the API." onRefresh={load} />
      <SectionCard title="Audit log">
        <table className="w-full text-sm">
          <thead>
            <tr>
              {["Time", "User", "Action", "Resource", "Status"].map((h) => (
                <th key={h} className={TABLE_TH_CLASS}>
                  {h}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {entries.map((e) => (
              <tr key={e.id}>
                <td className="px-6 py-2">{new Date(e.timestamp).toLocaleString()}</td>
                <td className="px-6 py-2">{e.username}</td>
                <td className="px-6 py-2">{e.action}</td>
                <td className="px-6 py-2 font-mono">{e.resource_id}</td>
                <td className="px-6 py-2">{e.status_code}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </SectionCard>
    </EditorialPage>
  );
}
