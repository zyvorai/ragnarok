import { useEffect, useState } from "react";
import { Users as UsersIcon, Plus, Trash2, Shield } from "lucide-react";
import { createUser, deleteUser, listUsers, type UserRecord } from "@/services/api";
import { useAuthStore } from "@/stores/auth";
import { useToastStore } from "@/stores/toast";
import { isAdminRole } from "@/utils/roles";

export default function Users() {
  const role = useAuthStore((s) => s.user?.role);
  const addToast = useToastStore((s) => s.addToast);
  const [users, setUsers] = useState<UserRecord[]>([]);
  const [loading, setLoading] = useState(true);
  const [form, setForm] = useState({
    username: "",
    email: "",
    password: "",
    role: "developer",
    allowed_namespaces: "",
  });

  const load = async () => {
    setLoading(true);
    try {
      setUsers(await listUsers());
    } catch {
      addToast("Failed to load users", "error");
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void load();
  }, []);

  if (!isAdminRole(role)) {
    return <div className="p-8 text-slate-400">Admin access required to manage users.</div>;
  }

  const onCreate = async () => {
    try {
      await createUser({
        username: form.username.trim(),
        email: form.email.trim(),
        password: form.password,
        role: form.role,
        allowed_namespaces: form.allowed_namespaces.trim() || undefined,
      });
      addToast("User created", "success");
      setForm({ username: "", email: "", password: "", role: "developer", allowed_namespaces: "" });
      await load();
    } catch {
      addToast("Failed to create user", "error");
    }
  };

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-bold text-white flex items-center gap-3">
          <UsersIcon className="h-6 w-6 text-primary-400" /> Users
        </h2>
        <p className="text-sm text-slate-400 mt-1">Admin user management and RBAC roles</p>
      </div>

      <div className="bg-surface-100 border border-primary-700/20 rounded-lg p-4 grid md:grid-cols-2 gap-3">
        <input
          placeholder="Username"
          value={form.username}
          onChange={(e) => setForm((f) => ({ ...f, username: e.target.value }))}
          className="bg-surface-200 border border-primary-700/20 rounded px-3 py-2 text-sm text-white"
        />
        <input
          placeholder="Email"
          value={form.email}
          onChange={(e) => setForm((f) => ({ ...f, email: e.target.value }))}
          className="bg-surface-200 border border-primary-700/20 rounded px-3 py-2 text-sm text-white"
        />
        <input
          type="password"
          placeholder="Password"
          value={form.password}
          onChange={(e) => setForm((f) => ({ ...f, password: e.target.value }))}
          className="bg-surface-200 border border-primary-700/20 rounded px-3 py-2 text-sm text-white"
        />
        <select
          value={form.role}
          onChange={(e) => setForm((f) => ({ ...f, role: e.target.value }))}
          className="bg-surface-200 border border-primary-700/20 rounded px-3 py-2 text-sm text-white"
        >
          <option value="admin">Admin</option>
          <option value="developer">Developer</option>
          <option value="viewer">Viewer</option>
        </select>
        <input
          placeholder="Allowed namespaces (comma-separated, optional)"
          value={form.allowed_namespaces}
          onChange={(e) => setForm((f) => ({ ...f, allowed_namespaces: e.target.value }))}
          className="md:col-span-2 bg-surface-200 border border-primary-700/20 rounded px-3 py-2 text-sm text-white"
        />
        <button
          type="button"
          onClick={() => void onCreate()}
          className="md:col-span-2 flex items-center justify-center gap-2 bg-primary-600 hover:bg-primary-500 text-white rounded px-4 py-2 text-sm"
        >
          <Plus className="h-4 w-4" /> Create user
        </button>
      </div>

      <div className="bg-surface-100 border border-primary-700/20 rounded-lg divide-y divide-primary-700/10">
        {loading ? (
          <p className="p-6 text-slate-400 text-sm">Loading…</p>
        ) : users.length === 0 ? (
          <p className="p-6 text-slate-400 text-sm">No users.</p>
        ) : (
          users.map((u) => (
            <div key={u.id} className="flex items-center justify-between px-4 py-3">
              <div>
                <p className="text-white font-medium flex items-center gap-2">
                  <Shield className="h-3.5 w-3.5 text-primary-400" />
                  {u.username}
                  <span className="text-xs text-slate-500 font-normal">{u.role}</span>
                </p>
                <p className="text-xs text-slate-400">{u.email}</p>
              </div>
              <button
                type="button"
                onClick={async () => {
                  if (!confirm(`Delete user ${u.username}?`)) return;
                  await deleteUser(u.id);
                  await load();
                }}
                className="text-red-400 hover:text-red-300 p-2"
              >
                <Trash2 className="h-4 w-4" />
              </button>
            </div>
          ))
        )}
      </div>
    </div>
  );
}
