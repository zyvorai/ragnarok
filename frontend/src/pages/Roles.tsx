// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState, useCallback } from "react";
import { Link } from "react-router-dom";
import { Shield, Key, Users } from "lucide-react";
import { getPermissionMatrix, type PermissionMatrixRow } from "@/services/api";
import { usePermissions } from "@/hooks/usePermissions";
import PageHeader from "@/components/PageHeader";
import EditorialPage from "@/components/editorial/EditorialPage";
import SectionCard from "@/components/ui/SectionCard";
import StatTile from "@/components/ui/StatTile";
import DataTableShell from "@/components/ui/DataTableShell";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import CustomRolesPanel from "@/components/rbac/CustomRolesPanel";
import { SURFACE_PANEL_CLASS, TABLE_TH_CLASS } from "@/utils/formClasses";

type Tab = "matrix" | "custom";

export default function Roles() {
  const { canManageUsers } = usePermissions();
  const [tab, setTab] = useState<Tab>("matrix");
  const [rows, setRows] = useState<PermissionMatrixRow[]>([]);
  const [validExtras, setValidExtras] = useState<string[]>([]);
  const [loading, setLoading] = useState(true);

  const loadMatrix = useCallback(() => {
    setLoading(true);
    getPermissionMatrix()
      .then((m) => {
        setRows(m.matrix);
        setValidExtras(m.valid_extra_permissions ?? []);
      })
      .catch(() => {
        setRows([]);
        setValidExtras([]);
      })
      .finally(() => setLoading(false));
  }, []);

  useEffect(() => {
    loadMatrix();
  }, [loadMatrix]);

  if (!canManageUsers) {
    return (
      <EditorialPage>
        <div className="p-8 text-[var(--ed-ink-secondary)]">
          You need the user_manage permission to view the permission matrix.
        </div>
      </EditorialPage>
    );
  }

  return (
    <EditorialPage>
      <PageHeader
        title="Roles & permissions"
        subtitle={
          <>
            Built-in roles, custom templates, and per-user extras on{" "}
            <Link to="/users" className="text-primary-400 hover:text-primary-300">
              Users
            </Link>
            .
          </>
        }
        icon={<Shield className="h-7 w-7" />}
        onRefresh={loadMatrix}
        refreshing={loading}
      />

      <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
        <StatTile label="Permissions" value={rows.length} hint="In built-in matrix" icon={Key} />
        <StatTile label="Built-in roles" value={3} hint="Admin, developer, viewer" icon={Shield} tone="info" />
        <StatTile
          label="Valid extras"
          value={validExtras.length}
          hint="Assignable per-user"
          icon={Key}
        />
        <StatTile label="View" value={tab === "matrix" ? "Matrix" : "Custom"} icon={Users} />
      </div>

      <div className={`${SURFACE_PANEL_CLASS} flex gap-2`}>
        <button
          type="button"
          onClick={() => setTab("matrix")}
          className={`px-3 py-1.5 text-sm rounded-md ${
            tab === "matrix"
              ? "bg-primary-600/30 text-primary-300"
              : "text-slate-400 hover:text-slate-200"
          }`}
        >
          Built-in matrix
        </button>
        <button
          type="button"
          onClick={() => setTab("custom")}
          className={`px-3 py-1.5 text-sm rounded-md ${
            tab === "custom"
              ? "bg-primary-600/30 text-primary-300"
              : "text-slate-400 hover:text-slate-200"
          }`}
        >
          Custom roles
        </button>
      </div>

      {tab === "custom" ? (
        <SectionCard
          title="Custom role templates"
          description="Reusable permission bundles assigned to users."
          icon={<Shield className="h-4 w-4" />}
        >
          <CustomRolesPanel />
        </SectionCard>
      ) : loading ? (
        <LoadingSpinner message="Loading permission matrix…" />
      ) : (
        <>
          {validExtras.length > 0 && (
            <SectionCard
              title="Valid extra permissions"
              description="Used in custom role templates and per-user extras on Users."
              icon={<Key className="h-4 w-4" />}
            >
              <div className="flex flex-wrap gap-2">
                {validExtras.map((id) => (
                  <span
                    key={id}
                    className="font-mono text-xs px-2 py-0.5 rounded bg-primary-700/20 text-primary-200"
                  >
                    {id}
                  </span>
                ))}
              </div>
            </SectionCard>
          )}

          <SectionCard
            title="Built-in permission matrix"
            description="Default grants for admin, developer, and viewer roles."
            icon={<Shield className="h-4 w-4" />}
          >
            <DataTableShell className="overflow-x-auto">
              <table className="min-w-full text-sm text-left">
                <thead>
                  <tr className="border-b border-slate-700/50">
                    <th className={`${TABLE_TH_CLASS} px-4`}>Permission</th>
                    <th className={`${TABLE_TH_CLASS} px-4`}>Description</th>
                    <th className={`${TABLE_TH_CLASS} px-4 text-center`}>Admin</th>
                    <th className={`${TABLE_TH_CLASS} px-4 text-center`}>Developer</th>
                    <th className={`${TABLE_TH_CLASS} px-4 text-center`}>Viewer</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-700/40">
                  {rows.map((row) => (
                    <tr key={row.permission} className="table-row-hover">
                      <td className="px-4 py-2 font-mono text-primary-200">{row.permission}</td>
                      <td className="px-4 py-2 text-slate-300">{row.description}</td>
                      <td className="px-4 py-2 text-center">{row.admin ? "✓" : "—"}</td>
                      <td className="px-4 py-2 text-center">{row.developer ? "✓" : "—"}</td>
                      <td className="px-4 py-2 text-center">{row.viewer ? "✓" : "—"}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </DataTableShell>
          </SectionCard>
        </>
      )}
    </EditorialPage>
  );
}
