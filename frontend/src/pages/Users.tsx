// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useMemo, useState } from "react";
import { Users as UsersIcon, Plus, Trash2, Shield, Pencil, LogOut } from "lucide-react";
import {
  createUser,
  deleteUser,
  listUsers,
  listCustomRoles,
  revokeSession,
  updateUser,
  type CustomRoleRecord,
  type UserRecord,
} from "@/services/api";
import { useToastStore } from "@/stores/toast";
import { useConfirm } from "@/hooks/useConfirm";
import ExtraPermissionsPicker from "@/components/rbac/ExtraPermissionsPicker";
import CustomRoleSelect from "@/components/rbac/CustomRoleSelect";
import NamespaceMultiSelect from "@/components/rbac/NamespaceMultiSelect";
import PageHeader from "@/components/PageHeader";
import EditorialPage from "@/components/editorial/EditorialPage";
import SectionCard from "@/components/ui/SectionCard";
import StatTile from "@/components/ui/StatTile";
import { INPUT_FIELD_CLASS, SURFACE_PANEL_CLASS } from "@/utils/formClasses";
import { usePermissions } from "@/hooks/usePermissions";

export default function Users() {
  const { canManageUsers } = usePermissions();
  const addToast = useToastStore((s) => s.addToast);
  const { confirm, confirmDialog } = useConfirm();
  const [users, setUsers] = useState<UserRecord[]>([]);
  const [customRoles, setCustomRoles] = useState<CustomRoleRecord[]>([]);
  const [loading, setLoading] = useState(true);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editExtra, setEditExtra] = useState("");
  const [editCustomRoleId, setEditCustomRoleId] = useState("");
  const [form, setForm] = useState({
    username: "",
    email: "",
    password: "",
    role: "developer",
    allowed_namespaces: "",
    extra_permissions: "",
    custom_role_id: "",
  });

  const roleNameById = (id: string | null | undefined) =>
    id ? customRoles.find((r) => r.id === id)?.name ?? id : null;

  const load = async () => {
    setLoading(true);
    try {
      const [u, cr] = await Promise.all([listUsers(), listCustomRoles().catch(() => [])]);
      setUsers(u);
      setCustomRoles(cr);
    } catch {
      addToast("Failed to load users", "error");
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void load();
    // Mount-once fetch; `load` is redefined every render, so including it would loop.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const adminCount = useMemo(() => users.filter((u) => u.role === "admin").length, [users]);
  const developerCount = useMemo(() => users.filter((u) => u.role === "developer").length, [users]);
  const viewerCount = useMemo(() => users.filter((u) => u.role === "viewer").length, [users]);

  if (!canManageUsers) {
    return (
      <EditorialPage>
        <div className="p-8 text-[var(--ed-ink-secondary)]">
          You need the user_manage permission to manage users.
        </div>
      </EditorialPage>
    );
  }

  const onCreate = async () => {
    try {
      await createUser({
        username: form.username.trim(),
        email: form.email.trim(),
        password: form.password,
        role: form.role,
        allowed_namespaces: form.allowed_namespaces.trim() || undefined,
        extra_permissions: form.extra_permissions.trim() || undefined,
        custom_role_id: form.custom_role_id.trim() || undefined,
      });
      addToast("User created", "success");
      setForm({
        username: "",
        email: "",
        password: "",
        role: "developer",
        allowed_namespaces: "",
        extra_permissions: "",
        custom_role_id: "",
      });
      await load();
    } catch {
      addToast("Failed to create user", "error");
    }
  };

  const revokeAllSessions = async (u: UserRecord) => {
    if (!(await confirm(`Revoke all active sessions for ${u.username}?`))) return;
    try {
      await revokeSession({ username: u.username, revoke_all: true });
      addToast(`Revoked sessions for ${u.username}`, "success");
    } catch {
      addToast("Failed to revoke sessions", "error");
    }
  };

  const saveExtras = async (u: UserRecord) => {
    try {
      await updateUser(u.id, {
        extra_permissions: editExtra.trim(),
        custom_role_id: editCustomRoleId.trim(),
      });
      addToast("User permissions updated", "success");
      setEditingId(null);
      await load();
    } catch {
      addToast("Failed to update user", "error");
    }
  };

  return (
    <EditorialPage>
      <PageHeader
        title="Users"
        subtitle="Admin user management, roles, and per-user extra permissions"
        icon={<UsersIcon className="h-7 w-7" />}
        onRefresh={load}
        refreshing={loading}
      />

      <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
        <StatTile label="Total users" value={users.length} icon={UsersIcon} />
        <StatTile label="Admins" value={adminCount} icon={Shield} tone="info" />
        <StatTile label="Developers" value={developerCount} icon={UsersIcon} />
        <StatTile label="Viewers" value={viewerCount} icon={UsersIcon} tone="default" />
      </div>

      <SectionCard
        title="Create user"
        description="Add a new account with role, namespace scope, and optional extras."
        icon={<Plus className="h-4 w-4" />}
      >
        <div className={`${SURFACE_PANEL_CLASS} grid md:grid-cols-2 gap-3`}>
          <input
            placeholder="Username"
            value={form.username}
            onChange={(e) => setForm((f) => ({ ...f, username: e.target.value }))}
            className={`${INPUT_FIELD_CLASS} text-sm`}
          />
          <input
            placeholder="Email"
            value={form.email}
            onChange={(e) => setForm((f) => ({ ...f, email: e.target.value }))}
            className={`${INPUT_FIELD_CLASS} text-sm`}
          />
          <input
            type="password"
            placeholder="Password"
            value={form.password}
            onChange={(e) => setForm((f) => ({ ...f, password: e.target.value }))}
            className={`${INPUT_FIELD_CLASS} text-sm`}
          />
          <select
            value={form.role}
            onChange={(e) => setForm((f) => ({ ...f, role: e.target.value }))}
            className={`${INPUT_FIELD_CLASS} text-sm`}
          >
            <option value="admin">Admin</option>
            <option value="developer">Developer</option>
            <option value="viewer">Viewer</option>
          </select>
          <div className="md:col-span-2">
            <p className="text-xs text-slate-500 mb-1">Allowed namespaces</p>
            <NamespaceMultiSelect
              value={form.allowed_namespaces}
              onChange={(v) => setForm((f) => ({ ...f, allowed_namespaces: v }))}
            />
          </div>
          <div>
            <p className="text-xs text-slate-500 mb-1">Custom role template</p>
            <CustomRoleSelect
              value={form.custom_role_id}
              onChange={(v) => setForm((f) => ({ ...f, custom_role_id: v }))}
            />
          </div>
          <div className="md:col-span-2">
            <p className="text-xs text-slate-500 mb-1">Extra permissions (per-user)</p>
            <ExtraPermissionsPicker
              value={form.extra_permissions}
              onChange={(v) => setForm((f) => ({ ...f, extra_permissions: v }))}
            />
          </div>
          <button
            type="button"
            onClick={() => void onCreate()}
            className="md:col-span-2 flex items-center justify-center gap-2 bg-primary-600 hover:bg-primary-500 text-white rounded px-4 py-2 text-sm"
          >
            <Plus className="h-4 w-4" /> Create user
          </button>
        </div>
      </SectionCard>

      <SectionCard
        title="User directory"
        description="Manage accounts, sessions, and per-user permission overrides."
        icon={<UsersIcon className="h-4 w-4" />}
      >
        <div className="divide-y divide-slate-700/40 overflow-hidden rounded-xl border border-primary-700/20">
          {loading ? (
            <p className="p-6 text-[var(--ed-ink-secondary)] text-sm">Loading…</p>
          ) : users.length === 0 ? (
            <p className="p-6 text-[var(--ed-ink-secondary)] text-sm">No users.</p>
          ) : (
            users.map((u) => (
              <div key={u.id} className="flex flex-wrap items-start justify-between gap-3 px-4 py-3">
                <div className="min-w-0 flex-1">
                  <p className="text-white font-medium flex items-center gap-2">
                    <Shield className="h-3.5 w-3.5 text-primary-400" />
                    {u.username}
                    <span className="text-xs text-slate-500 font-normal">{u.role}</span>
                  </p>
                  <p className="text-xs text-slate-400">{u.email}</p>
                  {editingId === u.id ? (
                    <div className="mt-2 flex flex-wrap gap-2 w-full">
                      <div className="w-full sm:w-48">
                        <CustomRoleSelect
                          value={editCustomRoleId}
                          onChange={setEditCustomRoleId}
                        />
                      </div>
                      <div className="flex-1 min-w-[200px]">
                        <ExtraPermissionsPicker
                          value={editExtra}
                          onChange={setEditExtra}
                        />
                      </div>
                      <button
                        type="button"
                        onClick={() => void saveExtras(u)}
                        className="text-xs text-primary-300 hover:text-primary-200"
                      >
                        Save
                      </button>
                      <button
                        type="button"
                        onClick={() => setEditingId(null)}
                        className="text-xs text-slate-400"
                      >
                        Cancel
                      </button>
                    </div>
                  ) : (
                    <p className="text-xs text-slate-500 mt-1">
                      Custom role: {roleNameById(u.custom_role_id) ?? "—"}
                      {" · "}
                      Extras: {u.extra_permissions || "—"}
                    </p>
                  )}
                </div>
                <div className="flex items-center gap-1">
                  <button
                    type="button"
                    title="Revoke all sessions"
                    onClick={() => void revokeAllSessions(u)}
                    className="text-slate-400 hover:text-amber-300 p-2"
                  >
                    <LogOut className="h-4 w-4" />
                  </button>
                  <button
                    type="button"
                    title="Edit extra permissions"
                    onClick={() => {
                      setEditingId(u.id);
                      setEditExtra(u.extra_permissions || "");
                      setEditCustomRoleId(u.custom_role_id ?? "");
                    }}
                    className="text-slate-400 hover:text-primary-300 p-2"
                  >
                    <Pencil className="h-4 w-4" />
                  </button>
                  <button
                    type="button"
                    onClick={async () => {
                      if (!(await confirm(`Delete user ${u.username}?`, { destructive: true }))) return;
                      await deleteUser(u.id);
                      await load();
                    }}
                    className="text-red-400 hover:text-red-300 p-2"
                  >
                    <Trash2 className="h-4 w-4" />
                  </button>
                </div>
              </div>
            ))
          )}
        </div>
      </SectionCard>
      {confirmDialog}
    </EditorialPage>
  );
}
