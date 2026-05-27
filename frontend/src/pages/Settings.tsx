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
import SessionsPanel from "@/components/settings/SessionsPanel";
import MfaPanel from "@/components/settings/MfaPanel";
import SecuritySettingsPanel from "@/components/settings/SecuritySettingsPanel";
import CompositeSovereignPanel from "@/components/settings/CompositeSovereignPanel";
import GovernancePanel from "@/components/settings/GovernancePanel";
import { ZyvorLicenseSettingsSection } from "@/components/ZyvorLicenseHelp";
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

  useEffect(() => {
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
    load();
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

  const Section = ({
    title,
    icon: Icon,
    children,
  }: {
    title: string;
    icon: React.ElementType;
    children: React.ReactNode;
  }) => (
    <div className="bg-surface-100 border border-primary-700/20 rounded-lg">
      <div className="flex items-center gap-2 px-4 py-3 border-b border-primary-700/20">
        <Icon className="h-4 w-4 text-primary-400" />
        <h3 className="text-sm font-semibold text-white">{title}</h3>
      </div>
      <div className="p-4">{children}</div>
    </div>
  );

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

  const tabs: { id: SettingsTab; label: string; icon: React.ElementType }[] = [
    { id: "account", label: "Account & security", icon: User },
    { id: "system", label: "System", icon: Server },
  ];
  if (canManageSettings) {
    tabs.push({ id: "admin", label: "Administration", icon: Lock });
  }

  return (
    <div className="space-y-6 max-w-4xl">
      <div>
        <h2 className="text-2xl font-bold text-white flex items-center gap-3">
          <SettingsIcon className="h-6 w-6 text-primary-400" /> Settings
        </h2>
        <p className="text-sm text-slate-400 mt-1">
          Account security, system health, and platform configuration
        </p>
      </div>

      <div className="flex flex-wrap gap-2 border-b border-primary-700/20 pb-2">
        {tabs.map(({ id, label, icon: Icon }) => (
          <button
            key={id}
            type="button"
            onClick={() => setTab(id)}
            className={`flex items-center gap-2 px-3 py-1.5 text-sm rounded-lg transition-colors ${
              tab === id
                ? "bg-primary-600 text-white"
                : "text-slate-400 hover:text-white hover:bg-surface-100"
            }`}
          >
            <Icon className="h-4 w-4" />
            {label}
          </button>
        ))}
      </div>

      {tab === "account" && (
        <div className="space-y-4">
          <Section title={t("settings.preferences")} icon={Globe}>
            <label className="block text-sm text-slate-400 mb-1">{t("settings.language")}</label>
            <select
              value={language}
              onChange={(e) => {
                const lng = e.target.value;
                setLanguage(lng);
                localStorage.setItem("ragnarok-lang", lng);
                void i18n.changeLanguage(lng);
              }}
              className="w-full px-3 py-2 bg-surface-50 border border-primary-700/20 rounded-lg text-sm text-white"
            >
              <option value="en">English</option>
              <option value="es">Español</option>
            </select>
            <p className="text-xs text-slate-500 mt-2">{t("settings.languageHint")}</p>
          </Section>

          <Section title="Multi-factor authentication" icon={Shield}>
            <MfaPanel />
          </Section>

          <Section title="Active sessions" icon={Shield}>
            <SessionsPanel />
          </Section>

          <ZyvorLicenseSettingsSection />
        </div>
      )}

      {tab === "system" && (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          <Section title="System Health" icon={Server}>
            <Row
              label="Status"
              value={String((health as Record<string, string>)?.status || "unknown")}
              status={(health as Record<string, string>)?.status === "ready" ? "ok" : "warn"}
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
          </Section>

          <Section title="Authentication" icon={Shield}>
            <Row label="OIDC" value={String(authConfig?.oidc_enabled ?? false)} />
            <Row label="LDAP" value={String(authConfig?.ldap_enabled ?? false)} />
            <Row
              label="AI (OpenAI)"
              value={authConfig?.openai_configured ? "Configured" : "Heuristic mode"}
            />
          </Section>

          <Section title="Confidential fabric" icon={Lock}>
            <CompositeSovereignPanel />
          </Section>

          <Section title="Database" icon={Database}>
            <Row label="Engine" value="SQLite" />
            <Row
              label="Status"
              value={checks.database?.status || "unknown"}
              status={checks.database?.status === "ok" ? "ok" : "error"}
            />
          </Section>

          <Section title="API" icon={Globe}>
            <Row label="Version" value="v0.2.0" />
            <Row label="Base URL" value="/api/v1" />
          </Section>
        </div>
      )}

      {tab === "admin" && canManageSettings && (
        <div className="space-y-4">
          <Section title="Confidential governance" icon={Lock}>
            <GovernancePanel />
          </Section>

          <Section title="Organization security" icon={Shield}>
            <SecuritySettingsPanel />
          </Section>

          <Section title="LDAP directory" icon={Shield}>
            <LdapSettingsPanel />
          </Section>

          <Section title="Notification channels" icon={Shield}>
            <NotificationsPanel />
          </Section>

          <Section title="Compliance export" icon={Globe}>
            <p className="text-xs text-slate-500 mb-3">
              Download a JSON snapshot for audit and compliance workflows.
            </p>
            <button
              type="button"
              disabled={exporting}
              onClick={() => void exportCompliance()}
              className="inline-flex items-center gap-2 px-3 py-1.5 text-sm bg-surface-50 hover:bg-surface-200 text-white rounded-lg border border-primary-700/20 disabled:opacity-50"
            >
              <Download className="h-4 w-4" />
              {exporting ? "Exporting…" : "Export compliance JSON"}
            </button>
          </Section>

          {authConfig?.grafana_url ? (
            <Section title="Grafana" icon={Globe}>
              <p className="text-xs text-slate-500 mb-2 break-all">{authConfig.grafana_url}</p>
              <a
                href={authConfig.grafana_url}
                target="_blank"
                rel="noreferrer"
                className="text-sm text-primary-400 hover:text-primary-300"
              >
                Open Grafana in new tab →
              </a>
            </Section>
          ) : null}
        </div>
      )}
    </div>
  );
}
