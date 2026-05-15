import { useCallback, useEffect, useState } from "react";
import { isAxiosError } from "axios";
import {
  Boxes,
  Cloud,
  GitBranch,
  Layers,
  Network,
  Radar,
  Shield,
  Trash2,
} from "lucide-react";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import ErrorAlert from "@/components/ui/ErrorAlert";
import { useAuthStore } from "@/stores/auth";
import { useToastStore } from "@/stores/toast";
import {
  getAuthConfig,
  getBackupPolicies,
  getClusters,
  getGitopsRepositories,
  getNetworkObservabilityAggregates,
  getNetworkPolicies,
  getObservabilityOverview,
  getTemplates,
  createBackupPolicy,
  createGitopsRepository,
  deleteBackupPolicy,
  deleteCluster,
  deleteGitopsRepository,
  registerCluster,
} from "@/services/api";
import type {
  AuthConfig,
  BackupPolicy,
  ClusterInfo,
  GitopsRepository,
  NetworkObservabilityAggregates,
  NetworkPolicySummary,
  ObservabilityOverview,
  VmTemplate,
} from "@/types";

type TabId =
  | "templates"
  | "clusters"
  | "policies"
  | "mesh"
  | "backups"
  | "gitops"
  | "grafana";

const tabs: { id: TabId; label: string; icon: typeof Layers }[] = [
  { id: "templates", label: "Templates", icon: Layers },
  { id: "clusters", label: "Clusters", icon: Cloud },
  { id: "policies", label: "Network policies", icon: Network },
  { id: "mesh", label: "Service mesh", icon: Radar },
  { id: "backups", label: "Backups (S3)", icon: Shield },
  { id: "gitops", label: "GitOps", icon: GitBranch },
  { id: "grafana", label: "Grafana", icon: Boxes },
];

export default function Platform() {
  const role = useAuthStore((s) => s.user?.role);
  const isAdmin = role === "admin";
  const canWrite = role === "admin" || role === "developer";
  const addToast = useToastStore((s) => s.addToast);

  const [tab, setTab] = useState<TabId>("templates");
  const [err, setErr] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  const [templates, setTemplates] = useState<VmTemplate[]>([]);
  const [clusters, setClusters] = useState<ClusterInfo[]>([]);
  const [policies, setPolicies] = useState<NetworkPolicySummary[]>([]);
  const [polNs, setPolNs] = useState("");
  const [overview, setOverview] = useState<ObservabilityOverview | null>(null);
  const [netAggregates, setNetAggregates] = useState<NetworkObservabilityAggregates | null>(null);
  const [meshAggNs, setMeshAggNs] = useState("");
  const [backups, setBackups] = useState<BackupPolicy[]>([]);
  const [gitops, setGitops] = useState<GitopsRepository[]>([]);
  const [authCfg, setAuthCfg] = useState<AuthConfig | null>(null);

  const [clusterForm, setClusterForm] = useState({
    name: "",
    api_server_url: "",
    description: "",
  });
  const [backupForm, setBackupForm] = useState({
    name: "",
    s3_endpoint: "",
    s3_bucket: "",
    schedule_cron: "0 2 * * *",
    namespace: "default",
  });
  const [gitForm, setGitForm] = useState({
    name: "",
    repo_url: "",
    branch: "main",
    tool: "flux" as "flux" | "argocd",
  });

  const loadTab = useCallback(async () => {
    setErr(null);
    setLoading(true);
    try {
      if (tab === "templates") {
        setTemplates(await getTemplates());
      } else if (tab === "clusters") {
        setClusters(await getClusters());
      } else if (tab === "policies") {
        setPolicies(await getNetworkPolicies(polNs || undefined));
      } else if (tab === "mesh") {
        const [ov, agg] = await Promise.all([
          getObservabilityOverview(),
          getNetworkObservabilityAggregates(meshAggNs.trim() || undefined).catch(() => null),
        ]);
        setOverview(ov);
        setNetAggregates(agg);
      } else if (tab === "backups") {
        setBackups(await getBackupPolicies());
      } else if (tab === "gitops") {
        setGitops(await getGitopsRepositories());
      } else if (tab === "grafana") {
        setAuthCfg(await getAuthConfig());
      }
    } catch (e: unknown) {
      let msg = "Request failed";
      if (isAxiosError(e)) {
        const d = e.response?.data as { error?: string; message?: string } | undefined;
        msg = d?.error || d?.message || e.message || msg;
      } else if (e instanceof Error) {
        msg = e.message;
      }
      setErr(msg);
    } finally {
      setLoading(false);
    }
  }, [tab, polNs, meshAggNs]);

  useEffect(() => {
    void loadTab();
  }, [loadTab]);

  const onRegisterCluster = async () => {
    if (!clusterForm.name.trim() || !clusterForm.api_server_url.trim()) {
      addToast("Name and API server URL are required", "error");
      return;
    }
    try {
      await registerCluster({
        name: clusterForm.name.trim(),
        api_server_url: clusterForm.api_server_url.trim(),
        description: clusterForm.description.trim() || undefined,
      });
      addToast("Cluster registered", "success");
      setClusterForm({ name: "", api_server_url: "", description: "" });
      setClusters(await getClusters());
    } catch {
      addToast("Failed to register cluster", "error");
    }
  };

  const onCreateBackup = async () => {
    try {
      await createBackupPolicy({
        name: backupForm.name.trim(),
        s3_endpoint: backupForm.s3_endpoint.trim(),
        s3_bucket: backupForm.s3_bucket.trim(),
        schedule_cron: backupForm.schedule_cron.trim(),
        namespace: backupForm.namespace.trim() || undefined,
      });
      addToast("Backup policy saved", "success");
      setBackupForm({
        name: "",
        s3_endpoint: "",
        s3_bucket: "",
        schedule_cron: "0 2 * * *",
        namespace: backupForm.namespace,
      });
      setBackups(await getBackupPolicies());
    } catch {
      addToast("Failed to save backup policy", "error");
    }
  };

  const onCreateGitops = async () => {
    try {
      await createGitopsRepository({
        name: gitForm.name.trim(),
        repo_url: gitForm.repo_url.trim(),
        branch: gitForm.branch.trim() || "main",
        tool: gitForm.tool,
      });
      addToast("GitOps repository registered", "success");
      setGitForm({ name: "", repo_url: "", branch: "main", tool: "flux" });
      setGitops(await getGitopsRepositories());
    } catch {
      addToast("Failed to register repository", "error");
    }
  };

  return (
    <div className="max-w-6xl mx-auto space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-white">Platform</h1>
        <p className="text-slate-400 text-sm mt-1">
          Templates, multi-cluster registry, network policies, mesh hints, backup targets, and
          GitOps metadata.
        </p>
        {!canWrite && (
          <p className="text-amber-500/90 text-sm mt-2">
            You are signed in with a read-only role. Forms for registering clusters, backup
            policies, and GitOps repos require Admin or Developer.
          </p>
        )}
      </div>

      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-primary-700/20 pb-3">
        <div className="flex flex-wrap gap-2">
          {tabs.map((t) => {
            const Icon = t.icon;
            const active = tab === t.id;
            return (
              <button
                key={t.id}
                type="button"
                onClick={() => setTab(t.id)}
                className={`inline-flex items-center gap-2 px-3 py-1.5 rounded-lg text-sm transition-colors ${
                  active
                    ? "bg-primary-500/20 text-primary-300 border border-primary-500/40"
                    : "text-slate-400 hover:text-white border border-transparent"
                }`}
              >
                <Icon className="h-4 w-4" />
                {t.label}
              </button>
            );
          })}
        </div>
        <button
          type="button"
          disabled={loading}
          onClick={() => void loadTab()}
          className="px-3 py-1.5 rounded-lg bg-surface-200 text-white text-sm border border-primary-700/20 disabled:opacity-50"
        >
          Refresh
        </button>
      </div>

      {err && <ErrorAlert message={err} onDismiss={() => setErr(null)} />}
      {loading && <LoadingSpinner className="text-slate-400 justify-center py-8" />}

      {!loading && tab === "templates" && (
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 divide-y divide-primary-700/10">
          {templates.length === 0 ? (
            <p className="p-6 text-slate-400 text-sm">No templates yet. Create one via API or admin tooling.</p>
          ) : (
            templates.map((t) => (
              <div key={t.id} className="p-4 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-2">
                <div>
                  <div className="text-white font-medium">{t.name}</div>
                  <div className="text-slate-500 text-xs mt-1">
                    {t.cpu} CPU · {t.memory} RAM · {t.disk} disk · {t.image}
                  </div>
                </div>
              </div>
            ))
          )}
        </div>
      )}

      {!loading && tab === "clusters" && (
        <div className="space-y-6">
          {isAdmin && (
            <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4 space-y-3">
              <h2 className="text-white text-sm font-semibold">Register cluster</h2>
              <div className="grid sm:grid-cols-2 gap-3">
                <input
                  placeholder="Name"
                  value={clusterForm.name}
                  onChange={(e) => setClusterForm((f) => ({ ...f, name: e.target.value }))}
                  className="px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm"
                />
                <input
                  placeholder="API server URL"
                  value={clusterForm.api_server_url}
                  onChange={(e) => setClusterForm((f) => ({ ...f, api_server_url: e.target.value }))}
                  className="px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm"
                />
                <input
                  placeholder="Description (optional)"
                  value={clusterForm.description}
                  onChange={(e) => setClusterForm((f) => ({ ...f, description: e.target.value }))}
                  className="px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm sm:col-span-2"
                />
              </div>
              <button
                type="button"
                onClick={() => void onRegisterCluster()}
                className="px-4 py-2 rounded-lg bg-primary-600 text-white text-sm hover:bg-primary-500"
              >
                Register
              </button>
            </div>
          )}
          <div className="bg-surface-100 rounded-lg border border-primary-700/20 divide-y divide-primary-700/10">
            {clusters.length === 0 ? (
              <p className="p-6 text-slate-400 text-sm">No clusters registered.</p>
            ) : (
              clusters.map((c) => (
                <div key={c.id} className="p-4 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-2">
                  <div>
                    <div className="text-white font-medium flex items-center gap-2">
                      {c.name}
                      {c.is_default && (
                        <span className="text-[10px] uppercase tracking-wide px-2 py-0.5 rounded bg-primary-500/20 text-primary-300">
                          default
                        </span>
                      )}
                    </div>
                    <div className="text-slate-500 text-xs mt-1 break-all">{c.api_server_url}</div>
                  </div>
                  {isAdmin && (
                    <button
                      type="button"
                      className="inline-flex items-center gap-1 text-xs text-red-400 hover:text-red-300"
                      onClick={async () => {
                        if (!confirm(`Delete cluster registration ${c.name}?`)) return;
                        try {
                          await deleteCluster(c.id);
                          setClusters(await getClusters());
                          addToast("Cluster removed", "success");
                        } catch {
                          addToast("Delete failed", "error");
                        }
                      }}
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                      Remove
                    </button>
                  )}
                </div>
              ))
            )}
          </div>
        </div>
      )}

      {!loading && tab === "policies" && (
        <div className="space-y-3">
          <div className="flex gap-2 items-center">
            <input
              placeholder="Namespace (empty = default from server)"
              value={polNs}
              onChange={(e) => setPolNs(e.target.value)}
              className="flex-1 px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm"
            />
            <button
              type="button"
              onClick={() => void loadTab()}
              className="px-3 py-2 rounded-lg bg-surface-200 text-white text-sm border border-primary-700/20"
            >
              Reload
            </button>
          </div>
          <div className="bg-surface-100 rounded-lg border border-primary-700/20 divide-y divide-primary-700/10">
            {policies.length === 0 ? (
              <p className="p-6 text-slate-400 text-sm">No NetworkPolicies in this namespace.</p>
            ) : (
              policies.map((p) => (
                <div key={`${p.namespace}/${p.name}`} className="p-4">
                  <div className="text-white text-sm font-medium">
                    {p.namespace}/{p.name}
                  </div>
                  <div className="text-slate-500 text-xs mt-1">
                    Types: {p.policy_types.length ? p.policy_types.join(", ") : "implicit"}
                  </div>
                </div>
              ))
            )}
          </div>
        </div>
      )}

      {!loading && tab === "mesh" && (
        overview ? (
        <div className="space-y-4">
          <div className="flex flex-wrap gap-2 items-end">
            <div className="flex-1 min-w-[12rem]">
              <label htmlFor="mesh-prom-ns" className="block text-xs text-slate-500 mb-1">
                Prometheus aggregates — namespace filter (optional)
              </label>
              <input
                id="mesh-prom-ns"
                placeholder="e.g. default (empty = cluster-wide)"
                value={meshAggNs}
                onChange={(e) => setMeshAggNs(e.target.value)}
                className="w-full px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm"
              />
            </div>
            <button
              type="button"
              onClick={() => void loadTab()}
              className="px-3 py-2 rounded-lg bg-surface-200 text-white text-sm border border-primary-700/20"
            >
              Reload metrics
            </button>
          </div>
          <div className="grid md:grid-cols-2 gap-4">
            <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
              <h2 className="text-white text-sm font-semibold mb-2">Istio (heuristic)</h2>
              {overview.service_mesh.istio.length === 0 ? (
                <p className="text-slate-500 text-xs">No namespaces matched Istio injection labels.</p>
              ) : (
                <ul className="text-xs text-slate-300 space-y-1">
                  {overview.service_mesh.istio.map((x) => (
                    <li key={x.namespace}>
                      <span className="text-white">{x.namespace}</span> — {x.reason}
                    </li>
                  ))}
                </ul>
              )}
            </div>
            <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
              <h2 className="text-white text-sm font-semibold mb-2">Linkerd (heuristic)</h2>
              {overview.service_mesh.linkerd.length === 0 ? (
                <p className="text-slate-500 text-xs">No namespaces matched Linkerd markers.</p>
              ) : (
                <ul className="text-xs text-slate-300 space-y-1">
                  {overview.service_mesh.linkerd.map((x) => (
                    <li key={x.namespace}>
                      <span className="text-white">{x.namespace}</span> — {x.reason}
                    </li>
                  ))}
                </ul>
              )}
            </div>
          </div>
          <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
            <h2 className="text-white text-sm font-semibold mb-2">Network observability</h2>
            <p className="text-slate-400 text-xs mb-2">{overview.network.notes}</p>
            <p className="text-slate-500 text-xs mb-1">
              Prometheus:{" "}
              <span className="text-primary-300 break-all">{overview.network.prometheus_url}</span>
            </p>
            <ul className="text-xs text-slate-400 font-mono space-y-1 mt-2">
              {overview.network.suggested_queries.map((q) => (
                <li key={q}>{q}</li>
              ))}
            </ul>
          </div>
          {netAggregates ? (
            <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4 space-y-4">
              <div>
                <h2 className="text-white text-sm font-semibold mb-1">Prometheus aggregates</h2>
                <p className="text-slate-500 text-xs">
                  Filter: {netAggregates.namespace_filter ?? "cluster-wide"} · {netAggregates.notes}
                </p>
              </div>
              {(
                [
                  ["Pod RX (top series)", netAggregates.pod_traffic_receive],
                  ["Pod TX (top series)", netAggregates.pod_traffic_transmit],
                  ["Cilium forward (if scraped)", netAggregates.cilium_forward],
                  ["Hubble flows (if scraped)", netAggregates.hubble_flows],
                ] as const
              ).map(([label, series]) => (
                <div key={label}>
                  <div className="text-slate-400 text-xs font-medium mb-1">{label}</div>
                  <div className="text-[10px] text-slate-500 font-mono break-all mb-1">{series.query}</div>
                  {series.samples.length === 0 ? (
                    <p className="text-slate-500 text-xs">No series (metric absent or no data).</p>
                  ) : (
                    <ul className="text-xs text-slate-300 space-y-0.5 max-h-32 overflow-y-auto">
                      {series.samples.slice(0, 12).map((s, i) => (
                        <li key={i} className="flex justify-between gap-2">
                          <span className="truncate text-slate-400">
                            {Object.entries(s.metric)
                              .map(([k, v]) => `${k}=${v}`)
                              .join(", ")}
                          </span>
                          <span className="text-primary-300 shrink-0">{s.value.toFixed(4)}</span>
                        </li>
                      ))}
                    </ul>
                  )}
                </div>
              ))}
            </div>
          ) : (
            <p className="text-slate-500 text-xs">
              Live Prometheus aggregates unavailable (check server logs or Prometheus URL in config).
            </p>
          )}
        </div>
        ) : (
          <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-6 text-slate-400 text-sm">
            Observability overview did not return data. Try Refresh, or verify the cluster API and
            Prometheus configuration.
          </div>
        )
      )}

      {!loading && tab === "backups" && (
        <div className="space-y-4">
          {canWrite && (
            <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4 space-y-3">
              <h2 className="text-white text-sm font-semibold">New backup policy (S3/MinIO)</h2>
              <p className="text-xs text-slate-500">
                Persists policy metadata in Ragnarok. A backup controller (for example Velero) must
                still be installed and configured on the cluster to execute scheduled backups to
                this target.
              </p>
              <div className="grid sm:grid-cols-2 gap-3">
                <input
                  placeholder="Policy name"
                  value={backupForm.name}
                  onChange={(e) => setBackupForm((f) => ({ ...f, name: e.target.value }))}
                  className="px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm"
                />
                <input
                  placeholder="Target namespace"
                  value={backupForm.namespace}
                  onChange={(e) => setBackupForm((f) => ({ ...f, namespace: e.target.value }))}
                  className="px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm"
                />
                <input
                  placeholder="S3 endpoint (https://minio:9000)"
                  value={backupForm.s3_endpoint}
                  onChange={(e) => setBackupForm((f) => ({ ...f, s3_endpoint: e.target.value }))}
                  className="px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm sm:col-span-2"
                />
                <input
                  placeholder="Bucket"
                  value={backupForm.s3_bucket}
                  onChange={(e) => setBackupForm((f) => ({ ...f, s3_bucket: e.target.value }))}
                  className="px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm"
                />
                <input
                  placeholder="Cron schedule"
                  value={backupForm.schedule_cron}
                  onChange={(e) => setBackupForm((f) => ({ ...f, schedule_cron: e.target.value }))}
                  className="px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm"
                />
              </div>
              <button
                type="button"
                onClick={() => void onCreateBackup()}
                className="px-4 py-2 rounded-lg bg-primary-600 text-white text-sm hover:bg-primary-500"
              >
                Save policy
              </button>
            </div>
          )}
          <div className="bg-surface-100 rounded-lg border border-primary-700/20 divide-y divide-primary-700/10">
            {backups.length === 0 ? (
              <p className="p-6 text-slate-400 text-sm">No backup policies.</p>
            ) : (
              backups.map((b) => (
                <div key={b.id} className="p-4 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-2">
                  <div>
                    <div className="text-white text-sm font-medium">{b.name}</div>
                    <div className="text-slate-500 text-xs mt-1 break-all">
                      {b.s3_endpoint} / {b.s3_bucket} · {b.schedule_cron}
                    </div>
                  </div>
                  {isAdmin && (
                    <button
                      type="button"
                      className="text-xs text-red-400 hover:text-red-300 inline-flex items-center gap-1"
                      onClick={async () => {
                        if (!confirm(`Delete backup policy ${b.name}?`)) return;
                        try {
                          await deleteBackupPolicy(b.id);
                          setBackups(await getBackupPolicies());
                          addToast("Deleted", "success");
                        } catch {
                          addToast("Delete failed", "error");
                        }
                      }}
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                      Delete
                    </button>
                  )}
                </div>
              ))
            )}
          </div>
        </div>
      )}

      {!loading && tab === "gitops" && (
        <div className="space-y-4">
          {canWrite && (
            <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4 space-y-3">
              <h2 className="text-white text-sm font-semibold">Register Git repository</h2>
              <div className="grid sm:grid-cols-2 gap-3">
                <input
                  placeholder="Name"
                  value={gitForm.name}
                  onChange={(e) => setGitForm((f) => ({ ...f, name: e.target.value }))}
                  className="px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm"
                />
                <select
                  value={gitForm.tool}
                  onChange={(e) =>
                    setGitForm((f) => ({ ...f, tool: e.target.value as "flux" | "argocd" }))
                  }
                  className="px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm"
                >
                  <option value="flux">Flux</option>
                  <option value="argocd">Argo CD</option>
                </select>
                <input
                  placeholder="Repository URL"
                  value={gitForm.repo_url}
                  onChange={(e) => setGitForm((f) => ({ ...f, repo_url: e.target.value }))}
                  className="px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm sm:col-span-2"
                />
                <input
                  placeholder="Branch"
                  value={gitForm.branch}
                  onChange={(e) => setGitForm((f) => ({ ...f, branch: e.target.value }))}
                  className="px-3 py-2 rounded-lg bg-surface-50 border border-primary-700/20 text-white text-sm"
                />
              </div>
              <button
                type="button"
                onClick={() => void onCreateGitops()}
                className="px-4 py-2 rounded-lg bg-primary-600 text-white text-sm hover:bg-primary-500"
              >
                Register
              </button>
            </div>
          )}
          <div className="bg-surface-100 rounded-lg border border-primary-700/20 divide-y divide-primary-700/10">
            {gitops.length === 0 ? (
              <p className="p-6 text-slate-400 text-sm">No GitOps repositories.</p>
            ) : (
              gitops.map((g) => (
                <div key={g.id} className="p-4 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-2">
                  <div>
                    <div className="text-white text-sm font-medium">{g.name}</div>
                    <div className="text-slate-500 text-xs mt-1 break-all">
                      {g.tool} · {g.repo_url} @ {g.branch}
                    </div>
                  </div>
                  {isAdmin && (
                    <button
                      type="button"
                      className="text-xs text-red-400 hover:text-red-300 inline-flex items-center gap-1"
                      onClick={async () => {
                        if (!confirm(`Delete GitOps repo ${g.name}?`)) return;
                        try {
                          await deleteGitopsRepository(g.id);
                          setGitops(await getGitopsRepositories());
                          addToast("Deleted", "success");
                        } catch {
                          addToast("Delete failed", "error");
                        }
                      }}
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                      Delete
                    </button>
                  )}
                </div>
              ))
            )}
          </div>
        </div>
      )}

      {!loading && tab === "grafana" && authCfg && (
        <div className="space-y-3">
          <p className="text-slate-400 text-sm">
            Set <code className="text-primary-300">GRAFANA_URL</code> on the API server. Prometheus
            URL from config:{" "}
            <span className="text-white break-all">{authCfg.prometheus_url}</span>
          </p>
          {authCfg.grafana_url ? (
            <div className="rounded-lg border border-primary-700/20 overflow-hidden bg-black/40 h-[min(70vh,640px)]">
              <iframe
                title="Grafana"
                src={authCfg.grafana_url}
                className="w-full h-full min-h-[480px] border-0"
                sandbox="allow-same-origin allow-scripts allow-forms"
              />
            </div>
          ) : (
            <p className="text-slate-500 text-sm">Grafana URL not configured.</p>
          )}
        </div>
      )}
    </div>
  );
}
