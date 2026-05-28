// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { type ReactNode, useEffect, useState } from "react";
import { Link } from "react-router-dom";
import {
  Activity,
  Brain,
  KeyRound,
  Lock,
  Server,
  Shield,
  Wifi,
  WifiOff,
} from "lucide-react";
import { getAuthConfig } from "@/services/api";
import { useAuthStore } from "@/stores/auth";
import { useSseConnectionStore } from "@/stores/sseConnection";
import { useVmStore } from "@/stores/vm";
import type { AuthConfig } from "@/types";

interface HeroProps {
  title: string;
  subtitle?: string;
  icon?: ReactNode;
  actions?: ReactNode;
  children?: ReactNode;
  hideBadges?: boolean;
}

interface BadgeProps {
  on: boolean;
  label: string;
  icon?: ReactNode;
  title?: string;
  tone?: "default" | "info" | "warn" | "error";
}

function Badge({ on, label, icon, title, tone = "default" }: BadgeProps) {
  const onCls =
    tone === "info"
      ? "border-sky-500/40 bg-sky-500/10 text-sky-200"
      : tone === "warn"
        ? "border-amber-500/40 bg-amber-500/10 text-amber-200"
        : tone === "error"
          ? "border-red-500/40 bg-red-500/10 text-red-200"
          : "border-emerald-500/40 bg-emerald-500/10 text-emerald-200";
  const offCls = "border-slate-700/60 bg-slate-800/40 text-slate-400";
  return (
    <span
      title={title}
      className={`inline-flex items-center gap-1.5 rounded-full border px-2.5 py-1 text-[11px] font-medium ${on ? onCls : offCls}`}
    >
      {icon}
      <span>{label}</span>
    </span>
  );
}

/** Machina-style page hero with gradient title and capability badges. */
export default function Hero({ title, subtitle, icon, actions, children, hideBadges }: HeroProps) {
  const { vms } = useVmStore();
  const user = useAuthStore((s) => s.user);
  const sseConnection = useSseConnectionStore((s) => s.connection);
  const [authConfig, setAuthConfig] = useState<AuthConfig | null>(null);

  useEffect(() => {
    getAuthConfig()
      .then(setAuthConfig)
      .catch(() => setAuthConfig(null));
  }, []);

  const liveConnected = sseConnection === "live";
  const connecting = sseConnection === "connecting";
  const running = vms.filter((v) => v.status === "running").length;
  const failed = vms.filter((v) => v.status === "failed").length;

  return (
    <div className="mb-6 rounded-2xl border border-slate-700/40 bg-gradient-to-br from-slate-900/70 via-slate-900/40 to-slate-800/40 p-5 backdrop-blur">
      <div className="flex flex-wrap items-start justify-between gap-4">
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-3">
            {icon && <span className="text-sky-300">{icon}</span>}
            <h1 className="bg-gradient-to-r from-white via-sky-100 to-violet-200 bg-clip-text text-2xl font-semibold tracking-tight text-transparent">
              {title}
            </h1>
          </div>
          {subtitle && <p className="mt-1 text-sm text-slate-400">{subtitle}</p>}
        </div>
        {actions && <div className="flex shrink-0 items-center gap-2">{actions}</div>}
      </div>

      {!hideBadges && (
        <div className="mt-4 flex flex-wrap items-center gap-2">
          <Badge
            on={liveConnected}
            label={liveConnected ? "Live" : connecting ? "Reconnecting…" : "Offline"}
            icon={liveConnected ? <Wifi className="h-3 w-3" /> : <WifiOff className="h-3 w-3" />}
            title="SSE event stream (/api/v1/events/stream)"
            tone={liveConnected ? "default" : connecting ? "warn" : "error"}
          />
          <Badge
            on={vms.length > 0}
            label={`${running} running / ${vms.length} VMs`}
            icon={<Server className="h-3 w-3" />}
            title="Cluster VM inventory"
            tone="info"
          />
          {failed > 0 && (
            <Badge
              on
              label={`${failed} failed`}
              icon={<Activity className="h-3 w-3" />}
              title="VMs in failed state"
              tone="error"
            />
          )}
          {authConfig && (
            <>
              <Badge
                on={authConfig.oidc_enabled}
                label={authConfig.oidc_enabled ? "OIDC" : "OIDC off"}
                icon={<KeyRound className="h-3 w-3" />}
                tone="info"
              />
              <Badge
                on={!!authConfig.ldap_enabled}
                label={authConfig.ldap_enabled ? "LDAP" : "LDAP off"}
                icon={<Shield className="h-3 w-3" />}
                tone="info"
              />
              <Badge
                on={!!authConfig.openai_configured}
                label={authConfig.openai_configured ? "AI configured" : "Heuristic AI"}
                icon={<Brain className="h-3 w-3" />}
                title={
                  authConfig.openai_configured
                    ? "OPENAI_API_KEY set for copilot"
                    : "Copilot uses heuristics without an LLM"
                }
                tone={authConfig.openai_configured ? "default" : "warn"}
              />
            </>
          )}
          <Link to="/confidential" className="inline-flex no-underline" title="Confidential compute hub">
            <Badge
              on={true}
              label="Confidential"
              icon={<Lock className="h-3 w-3" />}
              tone="info"
            />
          </Link>
          {user && (
            <Badge
              on
              label={user.role}
              icon={<Shield className="h-3 w-3" />}
              title={`Signed in as ${user.username}`}
              tone="info"
            />
          )}
        </div>
      )}

      {children && <div className="mt-4">{children}</div>}
    </div>
  );
}
