// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import {
  getComplianceReport,
  getDrAutomationStatus,
  getPluginMarketplace,
  getTemplateMarketplace,
} from "@/services/api";
import type { ComplianceReport, DrAutomationStatus, PluginMarketplace, TemplateMarketplace } from "@/types";

export default function EcosystemQuickCards() {
  const [compliance, setCompliance] = useState<ComplianceReport | null>(null);
  const [dr, setDr] = useState<DrAutomationStatus | null>(null);
  const [templates, setTemplates] = useState<TemplateMarketplace | null>(null);
  const [plugins, setPlugins] = useState<PluginMarketplace | null>(null);

  useEffect(() => {
    void Promise.all([
      getComplianceReport().then(setCompliance).catch(() => null),
      getDrAutomationStatus().then(setDr).catch(() => null),
      getTemplateMarketplace().then(setTemplates).catch(() => null),
      getPluginMarketplace().then(setPlugins).catch(() => null),
    ]);
  }, []);

  return (
    <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
      {compliance && (
        <div className="card-surface p-4">
          <h4 className="text-sm font-semibold text-white mb-2">Compliance report</h4>
          <p className="text-2xl font-bold text-emerald-300">
            {compliance.grade}{" "}
            <span className="text-sm font-normal text-slate-400">({compliance.score}/100)</span>
          </p>
          <p className="text-xs text-slate-500 mt-1">
            {compliance.controlsPassed}/{compliance.controlsTotal} controls passed
          </p>
          {compliance.findings.length > 0 && (
            <ul className="mt-2 text-xs text-amber-200/90 list-disc list-inside">
              {compliance.findings.slice(0, 3).map((f) => (
                <li key={f}>{f}</li>
              ))}
            </ul>
          )}
        </div>
      )}

      {dr && (
        <div className="card-surface p-4">
          <h4 className="text-sm font-semibold text-white mb-2">DR automation</h4>
          <p className={`text-sm ${dr.automationReady ? "text-emerald-300" : "text-amber-300"}`}>
            {dr.automationReady ? "Automation ready" : "Setup incomplete"}
          </p>
          <p className="text-xs text-slate-500 mt-1">
            {dr.backupCount} backups · {dr.scheduleCount} policies · {dr.restoreCount} restores
          </p>
        </div>
      )}

      {templates && (
        <div className="card-surface p-4">
          <h4 className="text-sm font-semibold text-white mb-2">Template marketplace</h4>
          <p className="text-sm text-white">{templates.total} listings</p>
          <p className="text-xs text-slate-500">
            {templates.community} community · {templates.tenant} tenant
          </p>
        </div>
      )}

      {plugins && (
        <div className="card-surface p-4">
          <h4 className="text-sm font-semibold text-white mb-2">Plugin marketplace</h4>
          <p className="text-sm text-white">{plugins.total} listings</p>
          <p className="text-xs text-slate-500">
            {plugins.curated} curated · {plugins.registered} registered
          </p>
        </div>
      )}
    </div>
  );
}
