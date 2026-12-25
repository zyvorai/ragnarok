// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { Plus, Pencil, Trash2, Shield } from "lucide-react";
import {
  createCustomRole,
  deleteCustomRole,
  listCustomRoles,
  updateCustomRole,
  type CustomRoleRecord,
} from "@/services/api";
import ExtraPermissionsPicker from "@/components/rbac/ExtraPermissionsPicker";
import { useToastStore } from "@/stores/toast";
import { useConfirm } from "@/hooks/useConfirm";

export default function CustomRolesPanel() {
  const addToast = useToastStore((s) => s.addToast);
  const { confirm, confirmDialog } = useConfirm();
  const [roles, setRoles] = useState<CustomRoleRecord[]>([]);
  const [loading, setLoading] = useState(true);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [form, setForm] = useState({
    name: "",
    description: "",
    permissions: "",
  });

  const load = async () => {
    setLoading(true);
    try {
      setRoles(await listCustomRoles());
    } catch {
      addToast("Failed to load custom roles", "error");
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void load();
    // Mount-once fetch; `load` is redefined every render, so including it would loop.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const resetForm = () => {
    setForm({ name: "", description: "", permissions: "" });
    setEditingId(null);
  };

  const onSave = async () => {
    if (!form.name.trim()) {
      addToast("Role name is required", "error");
      return;
    }
    try {
      if (editingId) {
        await updateCustomRole(editingId, {
          name: form.name.trim(),
          description: form.description.trim(),
          permissions: form.permissions,
        });
        addToast("Custom role updated", "success");
      } else {
        await createCustomRole({
          name: form.name.trim(),
          description: form.description.trim() || undefined,
          permissions: form.permissions || undefined,
        });
        addToast("Custom role created", "success");
      }
      resetForm();
      await load();
    } catch {
      addToast("Failed to save custom role", "error");
    }
  };

  const startEdit = (r: CustomRoleRecord) => {
    setEditingId(r.id);
    setForm({
      name: r.name,
      description: r.description,
      permissions: r.permissions,
    });
  };

  return (
    <div className="space-y-4">
      <p className="text-sm text-slate-400">
        Named permission bundles assigned to users on the Users page. Effective grants =
        built-in role + template + per-user extras.
      </p>

      <div className="card-surface p-4 space-y-3">
        <h3 className="text-sm font-semibold text-white flex items-center gap-2">
          {editingId ? <Pencil className="h-4 w-4" /> : <Plus className="h-4 w-4" />}
          {editingId ? "Edit custom role" : "New custom role"}
        </h3>
        <div className="grid md:grid-cols-2 gap-3">
          <input
            placeholder="Name (e.g. Auditor)"
            value={form.name}
            onChange={(e) => setForm((f) => ({ ...f, name: e.target.value }))}
            className="input-field text-sm"
          />
          <input
            placeholder="Description"
            value={form.description}
            onChange={(e) => setForm((f) => ({ ...f, description: e.target.value }))}
            className="input-field text-sm"
          />
        </div>
        <ExtraPermissionsPicker
          value={form.permissions}
          onChange={(v) => setForm((f) => ({ ...f, permissions: v }))}
        />
        <div className="flex gap-2">
          <button
            type="button"
            onClick={() => void onSave()}
            className="px-4 py-2 bg-primary-600 hover:bg-primary-500 text-white text-sm rounded-sm"
          >
            {editingId ? "Update" : "Create"}
          </button>
          {editingId ? (
            <button
              type="button"
              onClick={resetForm}
              className="px-4 py-2 text-slate-400 text-sm hover:text-slate-200"
            >
              Cancel
            </button>
          ) : null}
        </div>
      </div>

      <div className="rounded-lg border border-primary-700/20 divide-y divide-primary-700/10">
        {loading ? (
          <p className="p-6 text-slate-400 text-sm">Loading…</p>
        ) : roles.length === 0 ? (
          <p className="p-6 text-slate-400 text-sm">No custom roles yet.</p>
        ) : (
          roles.map((r) => (
            <div
              key={r.id}
              className="flex flex-wrap items-start justify-between gap-3 px-4 py-3 table-row-hover"
            >
              <div className="min-w-0">
                <p className="text-white font-medium flex items-center gap-2">
                  <Shield className="h-3.5 w-3.5 text-primary-400" />
                  {r.name}
                </p>
                {r.description ? (
                  <p className="text-xs text-slate-500 mt-0.5">{r.description}</p>
                ) : null}
                <p className="text-xs font-mono text-primary-200/80 mt-1 break-all">
                  {r.permissions || "—"}
                </p>
              </div>
              <div className="flex gap-1">
                <button
                  type="button"
                  onClick={() => startEdit(r)}
                  className="p-2 text-slate-400 hover:text-primary-300"
                  title="Edit"
                >
                  <Pencil className="h-4 w-4" />
                </button>
                <button
                  type="button"
                  onClick={async () => {
                    if (!(await confirm(`Delete custom role "${r.name}"?`, { destructive: true }))) return;
                    try {
                      await deleteCustomRole(r.id);
                      addToast("Custom role deleted", "success");
                      if (editingId === r.id) resetForm();
                      await load();
                    } catch {
                      addToast("Failed to delete custom role", "error");
                    }
                  }}
                  className="p-2 text-red-400 hover:text-red-300"
                  title="Delete"
                >
                  <Trash2 className="h-4 w-4" />
                </button>
              </div>
            </div>
          ))
        )}
      </div>
      {confirmDialog}
    </div>
  );
}
