// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

import { useState } from "react";
import { Copy, Shield } from "lucide-react";

interface Props {
  attestationMode?: string;
  schedulerWebhook?: {
    tlsListener?: boolean;
    namespaceLabel?: string;
  };
}

export default function EnforcementModePanel({ attestationMode, schedulerWebhook }: Props) {
  const [copied, setCopied] = useState(false);
  const label = schedulerWebhook?.namespaceLabel ?? "ragnarok.zyvor.dev/confidential-enforcement=true";
  const cmd = `kubectl label namespace <your-ns> ${label} --overwrite`;

  const copyCmd = async () => {
    try {
      await navigator.clipboard.writeText(cmd);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch {
      // Clipboard API may fail in some environments
    }
  };

  return (
    <div className="card-surface p-4">
      <h2 className="text-lg font-semibold text-white mb-1 flex items-center gap-2">
        <Shield className="h-5 w-5 text-[var(--ed-warning)]" />
        Enforcement mode
      </h2>
      <p className="text-sm text-slate-500 mb-3">
        Advisory: API placement checks only. Enforced: validating webhook on pod CREATE in labeled namespaces.
      </p>
      <dl className="text-sm space-y-2 mb-4">
        <div className="flex justify-between gap-4">
          <dt className="text-slate-500">Attestation</dt>
          <dd className="text-slate-200 font-mono text-xs">{attestationMode ?? "—"}</dd>
        </div>
        <div className="flex justify-between gap-4">
          <dt className="text-slate-500">Webhook TLS</dt>
          <dd className={schedulerWebhook?.tlsListener ? "text-[var(--ed-success)]" : "text-[var(--ed-warning)]"}>
            {schedulerWebhook?.tlsListener ? "listening :8443" : "not detected"}
          </dd>
        </div>
      </dl>
      <div className="flex items-start gap-2">
        <code className="flex-1 text-xs input-field py-2 text-slate-300 break-all">
          {cmd}
        </code>
        <button
          type="button"
          onClick={() => void copyCmd()}
          className="shrink-0 p-2 rounded border border-primary-700/25 text-slate-400 hover:text-white"
          title="Copy kubectl command"
        >
          <Copy className="h-4 w-4" />
        </button>
      </div>
      {copied && <p className="text-xs text-[var(--ed-success)] mt-2">Copied</p>}
    </div>
  );
}
