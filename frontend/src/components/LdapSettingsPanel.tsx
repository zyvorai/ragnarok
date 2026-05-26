// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { getLdapSettings, updateLdapSettings, testLdapSettings } from "@/services/api";
import { useToastStore } from "@/stores/toast";
import { usePermissions } from "@/hooks/usePermissions";

export default function LdapSettingsPanel() {
  const { canManageSettings } = usePermissions();
  const addToast = useToastStore((s) => s.addToast);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [form, setForm] = useState({
    enabled: false,
    url: "",
    base_dn: "",
    user_filter: "(uid={username})",
    default_role: "viewer",
    bind_dn: "",
    bind_password: "",
  });

  useEffect(() => {
    if (!canManageSettings) return;
    getLdapSettings()
      .then((s) => {
        setForm({
          enabled: s.enabled,
          url: s.url || "",
          base_dn: s.base_dn || "",
          user_filter: s.user_filter,
          default_role: s.default_role,
          bind_dn: s.bind_dn || "",
          bind_password: "",
        });
      })
      .catch(() => addToast("Failed to load LDAP settings", "error"))
      .finally(() => setLoading(false));
  }, [canManageSettings, addToast]);

  if (!canManageSettings) {
    return (
      <p className="text-sm text-slate-500">
        LDAP configuration requires the settings_admin permission.
      </p>
    );
  }

  if (loading) return <p className="text-sm text-slate-500">Loading LDAP settings…</p>;

  const save = async () => {
    setSaving(true);
    try {
      await updateLdapSettings({
        enabled: form.enabled,
        url: form.url || undefined,
        base_dn: form.base_dn || undefined,
        user_filter: form.user_filter,
        default_role: form.default_role,
        bind_dn: form.bind_dn || undefined,
        bind_password: form.bind_password || undefined,
      });
      addToast("LDAP settings saved", "success");
      setForm((f) => ({ ...f, bind_password: "" }));
    } catch {
      addToast("Failed to save LDAP settings", "error");
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="space-y-3">
      <label className="flex items-center gap-2 text-sm text-slate-300">
        <input
          type="checkbox"
          checked={form.enabled}
          onChange={(e) => setForm({ ...form, enabled: e.target.checked })}
        />
        Enable LDAP authentication
      </label>
      <input
        className="w-full px-3 py-2 bg-surface-50 border border-primary-700/20 rounded text-sm text-white"
        placeholder="ldap://ldap.example.com:389"
        value={form.url}
        onChange={(e) => setForm({ ...form, url: e.target.value })}
      />
      <input
        className="w-full px-3 py-2 bg-surface-50 border border-primary-700/20 rounded text-sm text-white"
        placeholder="dc=example,dc=com"
        value={form.base_dn}
        onChange={(e) => setForm({ ...form, base_dn: e.target.value })}
      />
      <input
        className="w-full px-3 py-2 bg-surface-50 border border-primary-700/20 rounded text-sm text-white font-mono"
        placeholder="User filter"
        value={form.user_filter}
        onChange={(e) => setForm({ ...form, user_filter: e.target.value })}
      />
      <select
        className="w-full px-3 py-2 bg-surface-50 border border-primary-700/20 rounded text-sm text-white"
        value={form.default_role}
        onChange={(e) => setForm({ ...form, default_role: e.target.value })}
      >
        <option value="viewer">viewer</option>
        <option value="developer">developer</option>
        <option value="admin">admin</option>
      </select>
      <input
        className="w-full px-3 py-2 bg-surface-50 border border-primary-700/20 rounded text-sm text-white"
        placeholder="Bind DN (optional)"
        value={form.bind_dn}
        onChange={(e) => setForm({ ...form, bind_dn: e.target.value })}
      />
      <input
        type="password"
        className="w-full px-3 py-2 bg-surface-50 border border-primary-700/20 rounded text-sm text-white"
        placeholder="Bind password (leave blank to keep)"
        value={form.bind_password}
        onChange={(e) => setForm({ ...form, bind_password: e.target.value })}
      />
      <div className="flex gap-2">
        <button
          type="button"
          disabled={saving}
          onClick={() => void save()}
          className="px-3 py-1.5 text-sm bg-primary-500 text-white rounded hover:bg-primary-600 disabled:opacity-50"
        >
          {saving ? "Saving…" : "Save LDAP settings"}
        </button>
        <button
          type="button"
          onClick={async () => {
            try {
              const r = await testLdapSettings();
              addToast(r.message, "success");
            } catch {
              addToast("LDAP test failed", "error");
            }
          }}
          className="px-3 py-1.5 text-sm bg-surface-50 text-slate-300 rounded border border-primary-700/20"
        >
          Test connection
        </button>
      </div>
      <p className="text-xs text-slate-500">
        Environment variables still apply as defaults. Saved settings are stored in the database.
      </p>
    </div>
  );
}
