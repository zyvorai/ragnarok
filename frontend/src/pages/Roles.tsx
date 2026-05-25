import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { Shield } from "lucide-react";
import { getPermissionMatrix, type PermissionMatrixRow } from "@/services/api";
import { usePermissions } from "@/hooks/usePermissions";
import LoadingSpinner from "@/components/ui/LoadingSpinner";

export default function Roles() {
  const { canManageUsers } = usePermissions();
  const [rows, setRows] = useState<PermissionMatrixRow[]>([]);
  const [validExtras, setValidExtras] = useState<string[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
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

  if (!canManageUsers) {
    return (
      <div className="p-8 text-slate-400">
        You need the user_manage permission to view the permission matrix.
      </div>
    );
  }

  if (loading) {
    return <LoadingSpinner message="Loading permission matrix…" />;
  }

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-bold text-white flex items-center gap-3">
          <Shield className="h-6 w-6 text-primary-400" />
          Roles &amp; permissions
        </h2>
        <p className="text-sm text-slate-400 mt-1">
          Built-in role matrix. Assign users a role on the{" "}
          <Link to="/users" className="text-primary-400 hover:text-primary-300">
            Users
          </Link>{" "}
          page; grants come from{" "}
          <code className="text-primary-300">GET /api/v1/auth/permissions</code>.
        </p>
      </div>

      {validExtras.length > 0 && (
        <div className="rounded-lg border border-primary-700/20 bg-surface-100 p-4">
          <h3 className="text-sm font-semibold text-white mb-2">Valid extra permissions</h3>
          <p className="text-xs text-slate-400 mb-2">
            Per-user extras (R3) — use the checkbox picker on Users.
          </p>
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
        </div>
      )}

      <div className="overflow-x-auto rounded-lg border border-primary-700/20">
        <table className="min-w-full text-sm text-left">
          <thead className="bg-surface-200 text-slate-400 uppercase text-xs">
            <tr>
              <th className="px-4 py-3">Permission</th>
              <th className="px-4 py-3">Description</th>
              <th className="px-4 py-3 text-center">Admin</th>
              <th className="px-4 py-3 text-center">Developer</th>
              <th className="px-4 py-3 text-center">Viewer</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-primary-700/10">
            {rows.map((row) => (
              <tr key={row.permission} className="bg-surface-100 hover:bg-surface-150">
                <td className="px-4 py-2 font-mono text-primary-200">{row.permission}</td>
                <td className="px-4 py-2 text-slate-300">{row.description}</td>
                <td className="px-4 py-2 text-center">{row.admin ? "✓" : "—"}</td>
                <td className="px-4 py-2 text-center">{row.developer ? "✓" : "—"}</td>
                <td className="px-4 py-2 text-center">{row.viewer ? "✓" : "—"}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
