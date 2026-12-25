// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { getSecuritySettings, updateSecuritySettings } from "@/services/api";
import { useToastStore } from "@/stores/toast";
import { usePermissions } from "@/hooks/usePermissions";

export default function SecuritySettingsPanel() {
  const { canManageSettings } = usePermissions();
  const addToast = useToastStore((s) => s.addToast);
  const [requireMfa, setRequireMfa] = useState(false);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (!canManageSettings) {
      setLoading(false);
      return;
    }
    getSecuritySettings()
      .then((s) => setRequireMfa(s.require_mfa))
      .catch(() => addToast("Failed to load security policy", "error"))
      .finally(() => setLoading(false));
  }, [canManageSettings, addToast]);

  if (!canManageSettings) {
    return (
      <p className="text-sm text-slate-500">
        Organization security policy requires the settings_admin permission.
      </p>
    );
  }

  const onSave = async () => {
    setSaving(true);
    try {
      const s = await updateSecuritySettings({ require_mfa: requireMfa });
      setRequireMfa(s.require_mfa);
      addToast("Security policy updated", "success");
    } catch {
      addToast("Failed to update security policy", "error");
    } finally {
      setSaving(false);
    }
  };

  if (loading) return <p className="text-slate-500 text-sm">Loading…</p>;

  return (
    <div className="space-y-3 text-sm">
      <p className="text-slate-400">
        When enabled, all local-password users must enable TOTP MFA before they can sign in.
        LDAP and OIDC users are not prompted for local MFA (federation handles authentication).
      </p>
      <label className="flex items-center gap-2 text-slate-300 cursor-pointer">
        <input
          type="checkbox"
          checked={requireMfa}
          onChange={(e) => setRequireMfa(e.target.checked)}
          className="rounded-sm border-primary-700/30"
        />
        Require MFA for local accounts
      </label>
      <button
        type="button"
        disabled={saving}
        onClick={() => void onSave()}
        className="px-3 py-1.5 bg-primary-600 text-white rounded-sm text-xs disabled:opacity-50"
      >
        {saving ? "Saving…" : "Save policy"}
      </button>
    </div>
  );
}
