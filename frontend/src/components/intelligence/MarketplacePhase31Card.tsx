// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import {
  getAwsInventory,
  getAzureInventory,
  getCommunityTemplates,
  getGcpInventory,
  getLatencyMap,
  getLoadBalancerPools,
  getMigrationPlan,
  getMirroringManifest,
  getMulticloudControlPlane,
  getPluginRatingsAll,
  publishCommunityTemplate,
  ratePlugin,
} from "@/services/api";
import type {
  CloudConnectorInventory,
  CommunityTemplateRow,
  LatencyMap,
  LoadBalancerPoolAdvice,
  MigrationPlan,
  MirroringManifest,
  MulticloudControlPlane,
  PluginRatingSummary,
} from "@/types";

export default function MarketplacePhase31Card() {
  const [controlPlane, setControlPlane] = useState<MulticloudControlPlane | null>(null);
  const [aws, setAws] = useState<CloudConnectorInventory | null>(null);
  const [azure, setAzure] = useState<CloudConnectorInventory | null>(null);
  const [gcp, setGcp] = useState<CloudConnectorInventory | null>(null);
  const [migration, setMigration] = useState<MigrationPlan | null>(null);
  const [mirror, setMirror] = useState<MirroringManifest | null>(null);
  const [lbPools, setLbPools] = useState<LoadBalancerPoolAdvice | null>(null);
  const [latency, setLatency] = useState<LatencyMap | null>(null);
  const [community, setCommunity] = useState<CommunityTemplateRow[]>([]);
  const [ratings, setRatings] = useState<PluginRatingSummary[]>([]);
  const [publishName, setPublishName] = useState("");
  const [publishDesc, setPublishDesc] = useState("");
  const [ratePluginId, setRatePluginId] = useState("zyvor-backup");
  const [rateValue, setRateValue] = useState(5);
  const [rateReview, setRateReview] = useState("");
  const [status, setStatus] = useState<string | null>(null);

  const refresh = useCallback(() => {
    void Promise.all([
      getMulticloudControlPlane().then(setControlPlane).catch(() => null),
      getAwsInventory().then(setAws).catch(() => null),
      getAzureInventory().then(setAzure).catch(() => null),
      getGcpInventory().then(setGcp).catch(() => null),
      getMigrationPlan("aws", "kubevirt").then(setMigration).catch(() => null),
      getMirroringManifest("traffic-mirror").then(setMirror).catch(() => null),
      getLoadBalancerPools().then(setLbPools).catch(() => null),
      getLatencyMap().then(setLatency).catch(() => null),
      getCommunityTemplates().then(setCommunity).catch(() => setCommunity([])),
      getPluginRatingsAll().then(setRatings).catch(() => setRatings([])),
    ]);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const handlePublish = async () => {
    if (!publishName.trim()) return;
    setStatus(null);
    try {
      await publishCommunityTemplate({
        name: publishName.trim(),
        description: publishDesc.trim() || undefined,
        spec: { cpu: 2, memory: "4Gi", image: "ubuntu:22.04" },
        confidential: false,
      });
      setPublishName("");
      setPublishDesc("");
      setStatus("Template published to community catalog.");
      refresh();
    } catch {
      setStatus("Failed to publish template.");
    }
  };

  const handleRate = async () => {
    setStatus(null);
    try {
      await ratePlugin(ratePluginId.trim(), { rating: rateValue, review: rateReview.trim() || undefined });
      setStatus("Rating saved.");
      refresh();
    } catch {
      setStatus("Failed to save rating.");
    }
  };

  const cloudCards = [aws, azure, gcp].filter(Boolean) as CloudConnectorInventory[];

  return (
    <div className="space-y-6">
      <p className="text-sm text-slate-400">
        Phases 31–40: per-cloud connectors, unified control plane, migration planner, network marketplace, and
        community sharing.
      </p>

      {status && (
        <p className="text-xs text-emerald-200/90 bg-emerald-500/10 border border-emerald-500/20 rounded px-3 py-2">
          {status}
        </p>
      )}

      {controlPlane && (
        <div className="card-surface p-4">
          <h3 className="text-sm font-semibold text-white mb-2">Unified control plane (34)</h3>
          <div className="grid grid-cols-3 gap-3 text-sm">
            <div>
              <div className="text-slate-500">KubeVirt VMs</div>
              <div className="text-xl text-white font-semibold">{controlPlane.kubevirtVms}</div>
            </div>
            <div>
              <div className="text-slate-500">Cloud instances</div>
              <div className="text-xl text-white font-semibold">{controlPlane.cloudInstances}</div>
            </div>
            <div>
              <div className="text-slate-500">Unified total</div>
              <div className="text-xl text-emerald-300 font-semibold">{controlPlane.unifiedTotal}</div>
            </div>
          </div>
          <p className="text-xs text-slate-500 mt-2">Status: {controlPlane.status}</p>
        </div>
      )}

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
        {cloudCards.map((c) => (
          <div key={c.provider} className="card-surface p-4">
            <h4 className="text-sm font-semibold text-white capitalize">{c.provider} connector</h4>
            <p className={`text-xs mt-1 ${c.enabled ? "text-emerald-300" : "text-slate-500"}`}>
              {c.enabled ? `Sync: ${c.syncState}` : "Not configured"}
            </p>
            <p className="text-xs text-slate-500 mt-1">{c.instances.length} instances</p>
            <p className="text-xs text-slate-600 mt-2">{c.hint}</p>
          </div>
        ))}
      </div>

      {migration && (
        <div className="card-surface p-4">
          <h3 className="text-sm font-semibold text-white mb-2">
            Migration planner (35): {migration.source} → {migration.target}
          </h3>
          <ol className="text-xs text-slate-400 list-decimal list-inside space-y-1">
            {migration.steps.map((s) => (
              <li key={s}>{s}</li>
            ))}
          </ol>
          <p className="text-xs text-amber-200/90 mt-2">{migration.advisory}</p>
        </div>
      )}

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        {mirror && (
          <div className="card-surface p-4">
            <h3 className="text-sm font-semibold text-white mb-2">Mirroring manifest (36)</h3>
            <pre className="text-xs text-slate-400 overflow-x-auto max-h-48 bg-slate-900/80 border border-slate-700/50 p-2 rounded">
              {mirror.manifest}
            </pre>
          </div>
        )}
        {lbPools && (
          <div className="card-surface p-4">
            <h3 className="text-sm font-semibold text-white mb-2">Load balancer pools (37)</h3>
            <p className="text-xs text-slate-400">
              MetalLB: {lbPools.metallbDetected ? "detected" : "not detected"}
            </p>
            <p className="text-xs text-slate-500 mt-1">
              Ingress: {lbPools.ingressClasses.length ? lbPools.ingressClasses.join(", ") : "none"}
            </p>
            <ul className="text-xs text-slate-400 mt-2 list-disc list-inside">
              {lbPools.recommendations.map((r) => (
                <li key={r}>{r}</li>
              ))}
            </ul>
          </div>
        )}
      </div>

      {latency && (
        <div className="card-surface p-4">
          <h3 className="text-sm font-semibold text-white mb-2">Latency map (38)</h3>
          <div className="grid grid-cols-1 sm:grid-cols-3 gap-2 text-xs">
            {latency.regions.map((r) => (
              <div key={`${r.region}-${r.peer}`} className="text-slate-400">
                {r.region} ↔ {r.peer}: <span className="text-white">{r.latencyMs}ms</span>
              </div>
            ))}
          </div>
          <p className="text-xs text-slate-500 mt-2">{latency.recommendation}</p>
        </div>
      )}

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <div className="card-surface p-4">
          <h3 className="text-sm font-semibold text-white mb-2">Community templates (39)</h3>
          <ul className="text-xs text-slate-400 space-y-1 mb-3 max-h-32 overflow-y-auto">
            {community.length === 0 && <li>No community templates yet.</li>}
            {community.map((t) => (
              <li key={t.id}>
                <span className="text-white">{t.name}</span> by {t.publisher}
              </li>
            ))}
          </ul>
          <div className="space-y-2">
            <input
              className="input-field text-xs"
              placeholder="Template name"
              value={publishName}
              onChange={(e) => setPublishName(e.target.value)}
            />
            <input
              className="input-field text-xs"
              placeholder="Description"
              value={publishDesc}
              onChange={(e) => setPublishDesc(e.target.value)}
            />
            <button
              type="button"
              onClick={() => void handlePublish()}
              className="text-xs px-3 py-1.5 rounded bg-primary-600 text-white hover:bg-primary-500"
            >
              Publish template
            </button>
          </div>
        </div>

        <div className="card-surface p-4">
          <h3 className="text-sm font-semibold text-white mb-2">Plugin ratings (40)</h3>
          <ul className="text-xs text-slate-400 space-y-1 mb-3 max-h-32 overflow-y-auto">
            {ratings.length === 0 && <li>No ratings yet.</li>}
            {ratings.map((r) => (
              <li key={r.pluginId}>
                <span className="text-white">{r.pluginId}</span>: {r.averageRating.toFixed(1)}★ ({r.ratingCount})
              </li>
            ))}
          </ul>
          <div className="space-y-2">
            <input
              className="input-field text-xs"
              placeholder="Plugin ID"
              value={ratePluginId}
              onChange={(e) => setRatePluginId(e.target.value)}
            />
            <input
              type="number"
              min={1}
              max={5}
              className="input-field text-xs"
              value={rateValue}
              onChange={(e) => setRateValue(Number(e.target.value))}
            />
            <input
              className="input-field text-xs"
              placeholder="Review (optional)"
              value={rateReview}
              onChange={(e) => setRateReview(e.target.value)}
            />
            <button
              type="button"
              onClick={() => void handleRate()}
              className="text-xs px-3 py-1.5 rounded bg-primary-600 text-white hover:bg-primary-500"
            >
              Submit rating
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
