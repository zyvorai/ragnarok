// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect } from "react";
import { useTranslation } from "react-i18next";
import i18n from "@/i18n";
import {
  Settings as SettingsIcon,
  Database,
  Shield,
  Globe,
  Server,
  RefreshCw,
  Download,
  User,
  Lock,
} from "lucide-react";
import api, { getAuthConfig, getComplianceExport } from "@/services/api";
import NotificationsPanel from "@/components/NotificationsPanel";
import LdapSettingsPanel from "@/components/LdapSettingsPanel";
import OidcSettingsPanel from "@/components/OidcSettingsPanel";
import SessionsPanel from "@/components/settings/SessionsPanel";
import MfaPanel from "@/components/settings/MfaPanel";
import SecuritySettingsPanel from "@/components/settings/SecuritySettingsPanel";
import CompositeSovereignPanel from "@/components/settings/CompositeSovereignPanel";
import GovernancePanel from "@/components/settings/GovernancePanel";
import AiProvidersPanel from "@/components/settings/AiProvidersPanel";
import PageHeader from "@/components/PageHeader";
import SectionCard from "@/components/ui/SectionCard";
import StatTile from "@/components/ui/StatTile";
import { ZyvorLicenseSettingsSection } from "@/components/ZyvorLicenseHelp";
import { INPUT_FIELD_CLASS, SURFACE_PANEL_CLASS } from "@/utils/formClasses";
import { APP_VERSION } from "@/utils/appInfo";
import { useToastStore } from "@/stores/toast";
import { usePermissions } from "@/hooks/usePermissions";
import type { AuthConfig } from "@/types";

type SettingsTab = "account" | "system" | "admin";

export default function Settings() {
  const { t } = useTranslation();
  const addToast = useToastStore((s) => s.addToast);
  const { canManageSettings } = usePermissions();
  const [tab, setTab] = useState<SettingsTab>("account");
  const [language, setLanguage] = useState(() => localStorage.getItem("ragnarok-lang") || "en");
  const [health, setHealth] = useState<Record<string, unknown> | null>(null);
  const [authConfig, setAuthConfig] = useState<AuthConfig | null>(null);
  const [loading, setLoading] = useState(true);
  const [exporting, setExporting] = useState(false);

  const load = async () => {
    setLoading(true);
    try {
      const [healthRes, authRes] = await Promise.allSettled([
        api.get("/../../ready"),
        getAuthConfig(),
      ]);
      if (healthRes.status === "fulfilled") setHealth(healthRes.value.data);
      if (authRes.status === "fulfilled") setAuthConfig(authRes.value);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void load();
  }, []);

  const exportCompliance = async () => {
    setExporting(true);
    try {
      const data = await getComplianceExport();
      const blob = new Blob([JSON.stringify(data, null, 2)], { type: "application/json" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `ragnarok-compliance-${new Date().toISOString().slice(0, 10)}.json`;
      a.click();
      URL.revokeObjectURL(url);
      addToast("Compliance report downloaded", "success");
    } catch {
      addToast("Export failed", "error");
    } finally {
      setExporting(false);
    }
  };

  const Row = ({
    label,
    value,
    status,
  }: {
    label: string;
    value: string;
    status?: "ok" | "error" | "warn";
  }) => (
    <div className="flex items-center justify-between py-2 border-b border-primary-700/10 last:border-0">
      <span className="text-sm text-slate-400">{label}</span>
      <div className="flex items-center gap-2">
        {status && (
          <span
            className={`w-2 h-2 rounded-full ${status === "ok" ? "bg-green-400" : status === "error" ? "bg-red-400" : "bg-yellow-400"}`}
          />
        )}
        <span className="text-sm text-white font-mono">{value}</span>
      </div>
    </div>
  );

  if (loading) {
    return (
      <div className="flex items-center justify-center py-12">
        <RefreshCw className="h-5 w-5 animate-spin text-slate-400" />
      </div>
    );
  }

  const checks =
    (health as Record<string, Record<string, Record<string, string>>> | null)?.checks || {};
  const systemStatus = String((health as Record<string, string>)?.status || "unknown");
  const authMethods = [
    authConfig?.oidc_enabled && "OIDC",
    authConfig?.ldap_enabled && "LDAP",
  ].filter(Boolean).length;

  const tabs: { id: SettingsTab; label: string; icon: React.ElementType }[] = [
    { id: "account", label: "Account & security", icon: User },
    { id: "system", label: "System", icon: Server },
  ];
  if (canManageSettings) {
    tabs.push({ id: "admin", label: "Administration", icon: Lock });
  }

  return (
    <div className="animate-fade-in space-y-6">
      <PageHeader
        title="Settings"
        subtitle="Account security, system health, and platform configuration"
        icon={<SettingsIcon className="h-7 w-7" />}
        onRefresh={load}
        refreshing={loading}
      />

      <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
        <StatTile
          label="System status"
          value={systemStatus}
          hint="Readiness probe"
          icon={Server}
          tone={systemStatus === "ready" ? "success" : "warning"}
        />
        <StatTile
          label="Kubernetes"
          value={checks.kubernetes?.status || "unknown"}
          icon={Server}
          tone={checks.kubernetes?.status === "ok" ? "success" : "danger"}
        />
        <StatTile
          label="Database"
          value={checks.database?.status || "unknown"}
          icon={Database}
          tone={checks.database?.status === "ok" ? "success" : "danger"}
        />
        <StatTile
          label="API version"
          value={`v${APP_VERSION}`}
          hint={`${authMethods} auth method${authMethods === 1 ? "" : "s"} enabled`}
          icon={Globe}
          tone="info"
        />
      </div>

      <div className={`${SURFACE_PANEL_CLASS} flex flex-wrap gap-2`}>
        {tabs.map(({ id, label, icon: Icon }) => (
          <button
            key={id}
            type="button"
            onClick={() => setTab(id)}
            className={`flex items-center gap-2 px-3 py-1.5 text-sm rounded-lg transition-colors ${
              tab === id
                ? "bg-primary-600 text-white"
                : "text-slate-400 hover:text-white hover:bg-slate-700/50"
            }`}
          >
            <Icon className="h-4 w-4" />
            {label}
          </button>
        ))}
      </div>

      {tab === "account" && (
        <div className="space-y-4">
          <SectionCard title={t("settings.preferences")} icon={<Globe className="h-4 w-4" />}>
            <label className="block text-sm text-slate-400 mb-1">{t("settings.language")}</label>
            <select
              value={language}
              onChange={(e) => {
                const lng = e.target.value;
                setLanguage(lng);
                localStorage.setItem("ragnarok-lang", lng);
                void i18n.changeLanguage(lng);
              }}
              className={INPUT_FIELD_CLASS + " text-sm"}
            >
              <option value="en">English</option>
              <option value="es">Español</option>
            </select>
            <p className="text-xs text-slate-500 mt-2">{t("settings.languageHint")}</p>
          </SectionCard>

          <SectionCard title="Multi-factor authentication" icon={<Shield className="h-4 w-4" />}>
            <MfaPanel />
          </SectionCard>

          <SectionCard title="Active sessions" icon={<Shield className="h-4 w-4" />}>
            <SessionsPanel />
          </SectionCard>

          <ZyvorLicenseSettingsSection />
        </div>
      )}

      {tab === "system" && (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          <SectionCard title="System Health" icon={<Server className="h-4 w-4" />}>
            <Row
              label="Status"
              value={systemStatus}
              status={systemStatus === "ready" ? "ok" : "warn"}
            />
            <Row
              label="Kubernetes"
              value={checks.kubernetes?.status || "unknown"}
              status={checks.kubernetes?.status === "ok" ? "ok" : "error"}
            />
            <Row
              label="Database"
              value={checks.database?.status || "unknown"}
              status={checks.database?.status === "ok" ? "ok" : "error"}
            />
          </SectionCard>

          <SectionCard title="Authentication" icon={<Shield className="h-4 w-4" />}>
            <Row label="OIDC" value={String(authConfig?.oidc_enabled ?? false)} />
            <Row label="LDAP" value={String(authConfig?.ldap_enabled ?? false)} />
            <Row
              label="Zyra AI"
              value={authConfig?.openai_configured ? "LLM configured" : "Heuristic mode"}
            />
          </SectionCard>

          <SectionCard title="Confidential fabric" icon={<Lock className="h-4 w-4" />}>
            <CompositeSovereignPanel />
          </SectionCard>

          <SectionCard title="Database" icon={<Database className="h-4 w-4" />}>
            <Row label="Engine" value="SQLite" />
            <Row
              label="Status"
              value={checks.database?.status || "unknown"}
              status={checks.database?.status === "ok" ? "ok" : "error"}
            />
          </SectionCard>

          <SectionCard title="API" icon={<Globe className="h-4 w-4" />}>
            <Row label="Version" value={`v${APP_VERSION}`} />
            <Row label="Base URL" value="/api/v1" />
          </SectionCard>
        </div>
      )}

      {tab === "admin" && canManageSettings && (
        <div className="space-y-4">
          <SectionCard title="AI Providers" icon={<Shield className="h-4 w-4" />}>
            <AiProvidersPanel />
          </SectionCard>

          <SectionCard title="Confidential governance" icon={<Lock className="h-4 w-4" />}>
            <GovernancePanel />
          </SectionCard>

          <SectionCard title="Organization security" icon={<Shield className="h-4 w-4" />}>
            <SecuritySettingsPanel />
          </SectionCard>

          <SectionCard title="OpenID Connect (OIDC)" icon={<Shield className="h-4 w-4" />}>
            <OidcSettingsPanel />
          </SectionCard>

          <SectionCard title="LDAP directory" icon={<Shield className="h-4 w-4" />}>
            <LdapSettingsPanel />
          </SectionCard>

          <SectionCard title="Notification channels" icon={<Shield className="h-4 w-4" />}>
            <NotificationsPanel />
          </SectionCard>

          <SectionCard title="Compliance export" icon={<Globe className="h-4 w-4" />}>
            <p className="text-xs text-slate-500 mb-3">
              Download a JSON snapshot for audit and compliance workflows.
            </p>
            <button
              type="button"
              disabled={exporting}
              onClick={() => void exportCompliance()}
              className="btn-secondary text-sm disabled:opacity-50"
            >
              <Download className="h-4 w-4" />
              {exporting ? "Exporting…" : "Export compliance JSON"}
            </button>
          </SectionCard>

          {authConfig?.grafana_url ? (
            <SectionCard title="Grafana" icon={<Globe className="h-4 w-4" />}>
              <p className="text-xs text-slate-500 mb-2 break-all">{authConfig.grafana_url}</p>
              <a
                href={authConfig.grafana_url}
                target="_blank"
                rel="noreferrer"
                className="text-sm text-primary-400 hover:text-primary-300"
              >
                Open Grafana in new tab →
              </a>
            </SectionCard>
          ) : null}
        </div>
      )}
    </div>
  );
}
