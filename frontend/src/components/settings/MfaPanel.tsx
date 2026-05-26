// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import {
  confirmMfa,
  disableMfa,
  generateMfaBackupCodes,
  getMfaStatus,
  setupMfa,
} from "@/services/api";
import { useToastStore } from "@/stores/toast";

export default function MfaPanel() {
  const addToast = useToastStore((s) => s.addToast);
  const [enabled, setEnabled] = useState(false);
  const [backupRemaining, setBackupRemaining] = useState(0);
  const [setup, setSetup] = useState<{ secret: string; otpauth_url: string } | null>(
    null,
  );
  const [code, setCode] = useState("");
  const [newBackupCodes, setNewBackupCodes] = useState<string[] | null>(null);
  const [loading, setLoading] = useState(true);

  const refresh = () => {
    getMfaStatus()
      .then((s) => {
        setEnabled(s.mfa_enabled);
        setBackupRemaining(s.backup_codes_remaining ?? 0);
      })
      .catch(() => setEnabled(false))
      .finally(() => setLoading(false));
  };

  useEffect(() => {
    refresh();
  }, []);

  const onSetup = async () => {
    try {
      const res = await setupMfa();
      setSetup(res);
      addToast("Scan the secret in your authenticator app", "success");
    } catch {
      addToast("MFA setup failed", "error");
    }
  };

  const onConfirm = async () => {
    try {
      await confirmMfa(code.trim());
      setSetup(null);
      setCode("");
      refresh();
      addToast("MFA enabled", "success");
    } catch {
      addToast("Invalid code or confirm failed", "error");
    }
  };

  const onDisable = async () => {
    try {
      await disableMfa(code.trim());
      setCode("");
      setNewBackupCodes(null);
      refresh();
      addToast("MFA disabled", "success");
    } catch {
      addToast("Disable failed — check your code", "error");
    }
  };

  const onGenerateBackupCodes = async () => {
    try {
      const res = await generateMfaBackupCodes(code.trim());
      setNewBackupCodes(res.codes);
      setCode("");
      refresh();
      addToast("Save these codes in a secure place — they are shown once", "success");
    } catch {
      addToast("Failed to generate backup codes", "error");
    }
  };

  if (loading) return <p className="text-slate-500 text-sm">Loading…</p>;

  return (
    <div className="space-y-3 text-sm">
      <p className="text-slate-400">
        TOTP two-factor authentication (Google Authenticator, 1Password, etc.).
      </p>
      <p className="text-slate-300">
        Status:{" "}
        <span className={enabled ? "text-success" : "text-slate-500"}>
          {enabled ? "Enabled" : "Disabled"}
        </span>
        {enabled && (
          <span className="text-slate-500 ml-2">
            · {backupRemaining} backup code{backupRemaining === 1 ? "" : "s"} remaining
          </span>
        )}
      </p>
      {!enabled && !setup && (
        <button
          type="button"
          onClick={() => void onSetup()}
          className="px-3 py-1.5 bg-primary-600 text-white rounded text-xs"
        >
          Set up MFA
        </button>
      )}
      {setup && (
        <div className="space-y-2 p-3 border border-primary-700/20 rounded bg-surface-200/50">
          <p className="text-xs text-slate-400 break-all">Secret: {setup.secret}</p>
          <a
            href={setup.otpauth_url}
            className="text-xs text-primary-400 break-all"
          >
            Open in authenticator
          </a>
          <input
            value={code}
            onChange={(e) => setCode(e.target.value)}
            placeholder="6-digit code"
            className="w-full px-2 py-1 bg-surface-100 border border-primary-700/20 rounded text-white text-sm"
          />
          <button
            type="button"
            onClick={() => void onConfirm()}
            className="px-3 py-1.5 bg-primary-600 text-white rounded text-xs"
          >
            Confirm & enable
          </button>
        </div>
      )}
      {enabled && (
        <div className="space-y-3">
          <input
            value={code}
            onChange={(e) => setCode(e.target.value)}
            placeholder="Authenticator or backup code"
            className="w-full px-2 py-1 bg-surface-100 border border-primary-700/20 rounded text-white text-sm"
          />
          <div className="flex flex-wrap gap-2">
            <button
              type="button"
              onClick={() => void onGenerateBackupCodes()}
              className="px-3 py-1.5 bg-surface-50 text-white rounded text-xs border border-primary-700/20"
            >
              Regenerate backup codes
            </button>
            <button
              type="button"
              onClick={() => void onDisable()}
              className="px-3 py-1.5 bg-red-600/80 text-white rounded text-xs"
            >
              Disable MFA
            </button>
          </div>
          {newBackupCodes && (
            <div className="p-3 border border-warning/30 rounded bg-warning/5">
              <p className="text-xs text-warning mb-2 font-medium">
                Copy these codes now — they will not be shown again:
              </p>
              <ul className="grid grid-cols-2 gap-1 font-mono text-xs text-white">
                {newBackupCodes.map((c) => (
                  <li key={c}>{c}</li>
                ))}
              </ul>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
