// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState, useMemo } from "react";
import { useNavigate, useParams } from "react-router-dom";
import { isAxiosError } from "axios";
import {
  Boxes,
  Camera,
  Cloud,
  Gauge,
  GitBranch,
  Layers,
  Network,
  Radar,
  RefreshCw,
  Shield,
  Trash2,
  Lock,
  Sparkles,
} from "lucide-react";
import PageHeader from "@/components/PageHeader";
import SectionCard from "@/components/ui/SectionCard";
import StatTile from "@/components/ui/StatTile";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import { SURFACE_PANEL_CLASS } from "@/utils/formClasses";
import {
  CONFIDENTIAL_TEMPLATE_PRESETS,
  presetToTemplatePayload,
  type HypervisorKind,
  type WorkloadProfile,
} from "@/lib/confidentialTemplatePresets";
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
  createTemplate,
  deleteTemplate,
  getClusterHealth,
  createBackupPolicy,
  createGitopsRepository,
  deleteBackupPolicy,
  triggerBackupPolicy,
  listVeleroBackups,
  restoreVeleroBackup,
  getGitopsSyncLog,
  getGitopsManifests,
  getGitopsDrift,
  reconcileGitopsRepository,
  getSnapshotSchedules,
  createSnapshotSchedule,
  deleteSnapshotSchedule,
  listQuotas,
  createQuota,
  deleteQuota,
  getGpuQuotaUsage,
  refreshGitopsSyncStatus,
  deleteCluster,
  deleteGitopsRepository,
  registerCluster,
  type SnapshotSchedule,
  type ResourceQuota,
} from "@/services/api";
import { canWriteRole } from "@/utils/roles";
import { usePermissions } from "@/hooks/usePermissions";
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
  | "snapshots"
  | "quotas"
  | "gitops"
  | "grafana";

const tabs: { id: TabId; label: string; icon: typeof Layers }[] = [
  { id: "templates", label: "Templates", icon: Layers },
  { id: "clusters", label: "Clusters", icon: Cloud },
  { id: "policies", label: "Network policies", icon: Network },
  { id: "mesh", label: "Service mesh", icon: Radar },
  { id: "backups", label: "Backups (S3)", icon: Shield },
  { id: "snapshots", label: "Snapshot schedules", icon: Camera },
  { id: "quotas", label: "Quotas", icon: Gauge },
  { id: "gitops", label: "GitOps", icon: GitBranch },
  { id: "grafana", label: "Grafana", icon: Boxes },
];

const VALID_SECTIONS: TabId[] = tabs.map((t) => t.id);

export default function Platform() {
  const { section } = useParams<{ section?: string }>();
  const navigate = useNavigate();
  const role = useAuthStore((s) => s.user?.role);
  const { canManageCluster, canManageQuotas, canGitopsWrite } = usePermissions();
  const canWrite = canWriteRole(role);
  const canEditGitops = canWrite && canGitopsWrite;
  const addToast = useToastStore((s) => s.addToast);

  const [tab, setTab] = useState<TabId>("templates");
  const [clusterHealth, setClusterHealth] = useState<Record<string, import("@/types").ClusterHealth>>({});
  const [templateForm, setTemplateForm] = useState({
    name: "",
    description: "",
    cpu: "2",
    memory: "4Gi",
    disk: "20Gi",
    image: "quay.io/containerdisks/ubuntu:22.04",
    network: "default",
    hypervisor: "cloud-hypervisor" as HypervisorKind,
    tee: "sev-snp" as "sev-snp" | "tdx",
    workload: "general" as WorkloadProfile,
  });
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
  const [veleroBackups, setVeleroBackups] = useState<
    Array<{ name: string; namespace: string; phase?: string; created_at?: string }>
  >([]);
  const [schedules, setSchedules] = useState<SnapshotSchedule[]>([]);
  const [quotas, setQuotas] = useState<ResourceQuota[]>([]);
  const [gpuPoolUsage, setGpuPoolUsage] = useState<number | null>(null);
  const [gitops, setGitops] = useState<GitopsRepository[]>([]);
  const [gitopsLogs, setGitopsLogs] = useState<
    Record<string, Array<{ id: string; status: string; message?: string; created_at: string }>>
  >({});
  const [authCfg, setAuthCfg] = useState<AuthConfig | null>(null);

  const [clusterForm, setClusterForm] = useState({
    name: "",
    api_server_url: "",
    description: "",
    kubeconfig_path: "",
  });
  const [backupForm, setBackupForm] = useState({
    name: "",
    s3_endpoint: "",
    s3_bucket: "",
    schedule_cron: "0 2 * * *",
    namespace: "default",
  });
  useEffect(() => {
    if (section && VALID_SECTIONS.includes(section as TabId)) {
      setTab(section as TabId);
    }
  }, [section]);

  const selectTab = (id: TabId) => {
    setTab(id);
    navigate(`/platform/${id}`);
  };

  const [gitForm, setGitForm] = useState({
    name: "",
    repo_url: "",
    branch: "main",
    tool: "flux" as "flux" | "argocd",
    auth_token: "",
  });
  const [scheduleForm, setScheduleForm] = useState({
    vm_name: "",
    namespace: "default",
    cron_expression: "0 2 * * *",
    retention_count: 3,
  });
  const [quotaForm, setQuotaForm] = useState({
    scope_type: "namespace" as "namespace" | "user",
    scope_value: "default",
    max_vms: "",
    max_cpu_cores: "",
    max_memory_gb: "",
    max_snp_vms: "",
    max_confidential_vcpu: "",
    max_gpu_confidential_pods: "",
  });

  const loadTab = useCallback(async () => {
    setErr(null);
    setLoading(true);
    try {
      if (tab === "templates") {
        setTemplates(await getTemplates());
      } else if (tab === "clusters") {
        const list = await getClusters();
        setClusters(list);
        const healthMap: Record<string, import("@/types").ClusterHealth> = {};
        await Promise.all(
          list.map(async (c) => {
            try {
              healthMap[c.id] = await getClusterHealth(c.id);
            } catch {
              /* ignore per-cluster probe errors */
            }
          }),
        );
        setClusterHealth(healthMap);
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
        const [policies, velero] = await Promise.all([
          getBackupPolicies(),
          listVeleroBackups().catch(() => []),
        ]);
        setBackups(policies);
        setVeleroBackups(velero);
      } else if (tab === "snapshots") {
        setSchedules(await getSnapshotSchedules());
      } else if (tab === "quotas") {
        setQuotas(await listQuotas());
        try {
          const u = await getGpuQuotaUsage();
          setGpuPoolUsage(u.gpuPoolWorkloads);
        } catch {
          setGpuPoolUsage(null);
        }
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
        kubeconfig_path: clusterForm.kubeconfig_path.trim() || undefined,
      });
      addToast("Cluster registered", "success");
      setClusterForm({ name: "", api_server_url: "", description: "", kubeconfig_path: "" });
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

  const onCreateSchedule = async () => {
    if (!scheduleForm.vm_name.trim()) {
      addToast("VM name is required", "error");
      return;
    }
    try {
      await createSnapshotSchedule({
        vm_name: scheduleForm.vm_name.trim(),
        namespace: scheduleForm.namespace.trim() || undefined,
        cron_expression: scheduleForm.cron_expression.trim(),
        retention_count: scheduleForm.retention_count,
      });
      addToast("Snapshot schedule created", "success");
      setScheduleForm({
        vm_name: "",
        namespace: scheduleForm.namespace,
        cron_expression: "0 2 * * *",
        retention_count: 3,
      });
      setSchedules(await getSnapshotSchedules());
    } catch {
      addToast("Failed to create schedule", "error");
    }
  };

  const onCreateQuota = async () => {
    if (!quotaForm.scope_value.trim()) {
      addToast("Scope value is required", "error");
      return;
    }
    try {
      await createQuota({
        scope_type: quotaForm.scope_type,
        scope_value: quotaForm.scope_value.trim(),
        max_vms: quotaForm.max_vms ? Number(quotaForm.max_vms) : undefined,
        max_cpu_cores: quotaForm.max_cpu_cores ? Number(quotaForm.max_cpu_cores) : undefined,
        max_memory_gb: quotaForm.max_memory_gb ? Number(quotaForm.max_memory_gb) : undefined,
        max_snp_vms: quotaForm.max_snp_vms ? Number(quotaForm.max_snp_vms) : undefined,
        max_confidential_vcpu: quotaForm.max_confidential_vcpu
          ? Number(quotaForm.max_confidential_vcpu)
          : undefined,
        max_gpu_confidential_pods: quotaForm.max_gpu_confidential_pods
          ? Number(quotaForm.max_gpu_confidential_pods)
          : undefined,
      });
      addToast("Quota created", "success");
      setQuotaForm({
        scope_type: quotaForm.scope_type,
        scope_value: "",
        max_vms: "",
        max_cpu_cores: "",
        max_memory_gb: "",
        max_snp_vms: "",
        max_confidential_vcpu: "",
        max_gpu_confidential_pods: "",
      });
      setQuotas(await listQuotas());
    } catch {
      addToast("Failed to create quota", "error");
    }
  };

  const onCreateGitops = async () => {
    try {
      await createGitopsRepository({
        name: gitForm.name.trim(),
        repo_url: gitForm.repo_url.trim(),
        branch: gitForm.branch.trim() || "main",
        tool: gitForm.tool,
        auth_token: gitForm.auth_token.trim() || undefined,
      });
      addToast("GitOps repository registered", "success");
      setGitForm({ name: "", repo_url: "", branch: "main", tool: "flux", auth_token: "" });
      setGitops(await getGitopsRepositories());
    } catch {
      addToast("Failed to register repository", "error");
    }
  };

  const activeTab = tabs.find((t) => t.id === tab);

  const healthyClusters = useMemo(
    () => Object.values(clusterHealth).filter((h) => h.reachable).length,
    [clusterHealth],
  );

  const enabledBackupPolicies = useMemo(
    () => backups.filter((b) => b.enabled).length,
    [backups],
  );

  const platformStatTiles = useMemo(() => {
    switch (tab) {
      case "templates":
        return [
          { label: "Templates", value: templates.length, hint: "Saved catalog entries", icon: Layers },
          {
            label: "Presets",
            value: CONFIDENTIAL_TEMPLATE_PRESETS.length,
            hint: "Confidential starters",
            icon: Lock,
          },
          {
            label: "Access",
            value: canWrite ? "Write" : "Read-only",
            hint: canWrite ? "Can create templates" : "View only",
            icon: Sparkles,
            tone: canWrite ? ("success" as const) : ("warning" as const),
          },
        ];
      case "clusters":
        return [
          { label: "Clusters", value: clusters.length, hint: "Registered targets", icon: Cloud },
          {
            label: "Reachable",
            value: healthyClusters,
            hint: "Health probe OK",
            icon: Cloud,
            tone: healthyClusters > 0 ? ("success" as const) : ("warning" as const),
          },
          {
            label: "Default",
            value: clusters.filter((c) => c.is_default).length,
            hint: "Default cluster registrations",
            icon: Boxes,
          },
        ];
      case "policies":
        return [
          { label: "Policies", value: policies.length, hint: polNs ? `NS: ${polNs}` : "Server default NS", icon: Network },
          {
            label: "Ingress",
            value: policies.filter((p) => p.policy_types.includes("Ingress")).length,
            hint: "With ingress type",
            icon: Shield,
          },
          {
            label: "Egress",
            value: policies.filter((p) => p.policy_types.includes("Egress")).length,
            hint: "With egress type",
            icon: Network,
          },
        ];
      case "mesh":
        return [
          {
            label: "Istio NS",
            value: overview?.service_mesh.istio.length ?? 0,
            hint: "Injection label matches",
            icon: Radar,
          },
          {
            label: "Linkerd NS",
            value: overview?.service_mesh.linkerd.length ?? 0,
            hint: "Linkerd detected",
            icon: Radar,
            tone: "info" as const,
          },
          {
            label: "Prometheus",
            value: netAggregates ? "Live" : "N/A",
            hint: meshAggNs ? `Filtered: ${meshAggNs}` : "Cluster-wide aggregates",
            icon: Gauge,
          },
        ];
      case "backups":
        return [
          { label: "S3 policies", value: backups.length, hint: `${enabledBackupPolicies} enabled`, icon: Shield, tone: "info" as const },
          { label: "Velero backups", value: veleroBackups.length, hint: "Cluster backup objects", icon: Camera },
          {
            label: "Completed",
            value: veleroBackups.filter((b) => b.phase === "Completed").length,
            hint: "Successful backups",
            icon: Shield,
            tone: "success" as const,
          },
        ];
      case "snapshots":
        return [
          { label: "Schedules", value: schedules.length, hint: "VM snapshot cron jobs", icon: Camera },
          {
            label: "Namespaces",
            value: new Set(schedules.map((s) => s.namespace)).size,
            hint: "With schedules",
            icon: Cloud,
          },
          { label: "Writable", value: canWrite ? "Yes" : "No", hint: "Can create schedules", icon: Sparkles },
        ];
      case "quotas":
        return [
          { label: "Quotas", value: quotas.length, hint: "Resource limits defined", icon: Gauge, tone: "info" as const },
          {
            label: "GPU pool",
            value: gpuPoolUsage ?? "—",
            hint: "Confidential GPU workloads",
            icon: Gauge,
          },
          {
            label: "Namespace",
            value: quotas.filter((q) => q.scope_type === "namespace").length,
            hint: "Namespace-scoped quotas",
            icon: Cloud,
          },
        ];
      case "gitops":
        return [
          { label: "Repositories", value: gitops.length, hint: "Flux / Argo CD repos", icon: GitBranch, tone: "info" as const },
          {
            label: "Flux",
            value: gitops.filter((g) => g.tool === "flux").length,
            hint: "Flux registrations",
            icon: GitBranch,
          },
          {
            label: "Argo CD",
            value: gitops.filter((g) => g.tool === "argocd").length,
            hint: "Argo CD registrations",
            icon: GitBranch,
          },
        ];
      case "grafana":
        return [
          {
            label: "Grafana",
            value: authCfg?.grafana_url ? "Configured" : "Missing",
            hint: authCfg?.grafana_url ? "Embed available" : "Set GRAFANA_URL",
            icon: Boxes,
            tone: authCfg?.grafana_url ? ("success" as const) : ("warning" as const),
          },
          {
            label: "Prometheus",
            value: authCfg?.prometheus_url ? "Configured" : "Missing",
            hint: "Metrics backend URL",
            icon: Gauge,
            tone: authCfg?.prometheus_url ? ("success" as const) : ("default" as const),
          },
          { label: "Embed", value: authCfg?.grafana_url ? "Ready" : "Off", hint: "Dashboard iframe", icon: Radar },
        ];
      default:
        return [];
    }
  }, [
    tab,
    templates.length,
    clusters,
    healthyClusters,
    policies,
    polNs,
    overview,
    netAggregates,
    meshAggNs,
    backups.length,
    enabledBackupPolicies,
    veleroBackups,
    schedules,
    quotas,
    gpuPoolUsage,
    gitops,
    authCfg,
    canWrite,
  ]);

  return (
    <div className="animate-fade-in mx-auto max-w-6xl space-y-6">
      <PageHeader
        title="Platform"
        subtitle={
          activeTab
            ? `${activeTab.label} — templates, clusters, backups, quotas, and GitOps`
            : "Templates, multi-cluster registry, Velero backups, snapshot schedules, quotas, network policies, and GitOps sync."
        }
        icon={<Boxes className="h-7 w-7" />}
        onRefresh={() => void loadTab()}
        refreshing={loading}
      />
      {!canWrite && (
        <p className="text-amber-500/90 text-sm -mt-4">
          You are signed in with a read-only role. Forms for registering clusters, backup
          policies, and GitOps repos require Admin or Developer.
        </p>
      )}

      {platformStatTiles.length > 0 && (
        <div className="grid grid-cols-2 gap-4 lg:grid-cols-3">
          {platformStatTiles.map((tile) => (
            <StatTile
              key={tile.label}
              label={tile.label}
              value={tile.value}
              hint={tile.hint}
              icon={tile.icon}
              tone={tile.tone}
            />
          ))}
        </div>
      )}

      <div className={`${SURFACE_PANEL_CLASS} flex flex-wrap items-center justify-between gap-2`}>
        <div className="flex flex-wrap gap-2">
          {tabs.map((t) => {
            const Icon = t.icon;
            const active = tab === t.id;
            return (
              <button
                key={t.id}
                type="button"
                onClick={() => selectTab(t.id)}
                className={`tab-chip inline-flex items-center gap-2 ${active ? "tab-chip-active" : ""}`}
              >
                <Icon className="h-4 w-4" />
                {t.label}
              </button>
            );
          })}
        </div>
      </div>

      {err && <ErrorAlert message={err} onDismiss={() => setErr(null)} />}
      {loading && <LoadingSpinner className="text-slate-400 justify-center py-8" />}

      {!loading && tab === "templates" && (
        <div className="space-y-4">
          <SectionCard
            title="Confidential computing presets"
            description="Starter templates for hypervisor, TEE, and workload profile."
            icon={<Lock className="h-4 w-4" />}
          >
          <div className="space-y-3">
            <div className="grid sm:grid-cols-2 gap-3">
              {CONFIDENTIAL_TEMPLATE_PRESETS.map((preset) => (
                <div
                  key={preset.id}
                  className="card-surface p-3 flex flex-col gap-2"
                >
                  <div className="text-white text-sm font-medium">{preset.name}</div>
                  <p className="text-slate-500 text-xs flex-1">{preset.description}</p>
                  <div className="flex flex-wrap gap-1.5 text-[10px] uppercase tracking-wide">
                    <span className="px-1.5 py-0.5 rounded bg-primary-700/30 text-primary-300">
                      {preset.hypervisor}
                    </span>
                    <span className="px-1.5 py-0.5 rounded bg-emerald-900/40 text-emerald-300">
                      {preset.tee}
                    </span>
                    <span className="px-1.5 py-0.5 rounded bg-slate-700/50 text-slate-400">
                      {preset.workload}
                    </span>
                  </div>
                  {canWrite && (
                    <div className="flex flex-wrap gap-2 pt-1">
                      <button
                        type="button"
                        onClick={async () => {
                          try {
                            const payload = presetToTemplatePayload(preset);
                            await createTemplate(payload);
                            addToast(`Saved “${preset.name}”`, "success");
                            setTemplates(await getTemplates());
                          } catch {
                            addToast("Failed to save preset", "error");
                          }
                        }}
                        className="text-xs px-2 py-1 rounded bg-primary-600 text-white hover:bg-primary-500"
                      >
                        Save to catalog
                      </button>
                      <button
                        type="button"
                        onClick={() =>
                          navigate(`/vms/create?preset=${encodeURIComponent(preset.id)}`)
                        }
                        className="text-xs px-2 py-1 rounded border border-primary-700/30 text-slate-300 hover:bg-slate-700/50"
                      >
                        Open in wizard
                      </button>
                    </div>
                  )}
                </div>
              ))}
            </div>
          </div>
          </SectionCard>

          {canWrite && (
            <SectionCard
              title="New template"
              description="Create a custom VM template for the catalog."
              icon={<Sparkles className="h-4 w-4" />}
            >
            <div className="space-y-3">
              <div className="grid sm:grid-cols-2 gap-3">
                <input
                  placeholder="Name"
                  value={templateForm.name}
                  onChange={(e) => setTemplateForm((f) => ({ ...f, name: e.target.value }))}
                  className="input-field text-sm"
                />
                <input
                  placeholder="Description"
                  value={templateForm.description}
                  onChange={(e) => setTemplateForm((f) => ({ ...f, description: e.target.value }))}
                  className="input-field text-sm"
                />
                <input
                  placeholder="CPU"
                  value={templateForm.cpu}
                  onChange={(e) => setTemplateForm((f) => ({ ...f, cpu: e.target.value }))}
                  className="input-field text-sm"
                />
                <input
                  placeholder="Memory (4Gi)"
                  value={templateForm.memory}
                  onChange={(e) => setTemplateForm((f) => ({ ...f, memory: e.target.value }))}
                  className="input-field text-sm"
                />
                <input
                  placeholder="Disk (20Gi)"
                  value={templateForm.disk}
                  onChange={(e) => setTemplateForm((f) => ({ ...f, disk: e.target.value }))}
                  className="input-field text-sm"
                />
                <input
                  placeholder="Container disk image"
                  value={templateForm.image}
                  onChange={(e) => setTemplateForm((f) => ({ ...f, image: e.target.value }))}
                  className="input-field text-sm sm:col-span-2"
                />
                <select
                  value={templateForm.hypervisor}
                  onChange={(e) =>
                    setTemplateForm((f) => ({
                      ...f,
                      hypervisor: e.target.value as HypervisorKind,
                    }))
                  }
                  className="input-field text-sm"
                  title="Hypervisor"
                >
                  <option value="cloud-hypervisor">Cloud Hypervisor</option>
                  <option value="kata-clh">Kata CLH</option>
                  <option value="kubevirt-qemu">KubeVirt QEMU</option>
                </select>
                <select
                  value={templateForm.tee}
                  onChange={(e) =>
                    setTemplateForm((f) => ({
                      ...f,
                      tee: e.target.value as "sev-snp" | "tdx",
                    }))
                  }
                  className="input-field text-sm"
                  title="TEE"
                >
                  <option value="sev-snp">SEV-SNP</option>
                  <option value="tdx">Intel TDX</option>
                </select>
                <select
                  value={templateForm.workload}
                  onChange={(e) =>
                    setTemplateForm((f) => ({
                      ...f,
                      workload: e.target.value as WorkloadProfile,
                    }))
                  }
                  className="input-field text-sm sm:col-span-2"
                  title="Workload"
                >
                  <option value="general">General workload</option>
                  <option value="ai-inference">AI inference</option>
                  <option value="database">Database</option>
                  <option value="edge">Edge / container</option>
                </select>
              </div>
              <button
                type="button"
                disabled={!templateForm.name.trim()}
                onClick={async () => {
                  try {
                    const preset = CONFIDENTIAL_TEMPLATE_PRESETS.find(
                      (p) =>
                        p.hypervisor === templateForm.hypervisor &&
                        p.tee === templateForm.tee &&
                        p.workload === templateForm.workload,
                    );
                    const confidentialSpec = preset?.confidential ?? {
                      apiVersion: "v1",
                      enabled: true,
                      tee: templateForm.tee,
                      attestation: { required: true, policy: "strict" as const },
                      isolation: {
                        vtpm: true,
                        encryptedState: true,
                        debugAllowed: false,
                      },
                      secrets: { releasePolicy: "attest-gated" as const, provider: "vault" as const },
                    };
                    await createTemplate({
                      name: templateForm.name.trim(),
                      description: templateForm.description.trim() || undefined,
                      cpu: Number(templateForm.cpu) || 2,
                      memory: templateForm.memory,
                      disk: templateForm.disk,
                      image: templateForm.image,
                      network: templateForm.network || undefined,
                      labels: {
                        "ragnarok.zyvor.dev/template-profile": `confidential-${templateForm.hypervisor}`,
                        "ragnarok.zyvor.dev/hypervisor": templateForm.hypervisor,
                        "ragnarok.zyvor.dev/tee": templateForm.tee,
                        "ragnarok.zyvor.dev/workload": templateForm.workload,
                        "ragnarok.zyvor.dev/confidential-spec": JSON.stringify(confidentialSpec),
                      },
                    });
                    addToast("Template created", "success");
                    setTemplates(await getTemplates());
                    setTemplateForm((f) => ({ ...f, name: "", description: "" }));
                  } catch {
                    addToast("Failed to create template", "error");
                  }
                }}
                className="px-4 py-2 rounded-lg bg-primary-600 text-white text-sm hover:bg-primary-500 disabled:opacity-50"
              >
                Save template
              </button>
            </div>
            </SectionCard>
          )}
          <SectionCard
            title="Template catalog"
            description="Saved templates available in the VM creation wizard."
            icon={<Layers className="h-4 w-4" />}
          >
          <div className="divide-y divide-slate-700/40">
            {templates.length === 0 ? (
              <p className="p-6 text-slate-400 text-sm">No templates yet. Create one above or use the VM wizard.</p>
            ) : (
              templates.map((t) => (
                <div key={t.id} className="p-4 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-2">
                  <div>
                    <div className="text-white font-medium">{t.name}</div>
                    <div className="text-slate-500 text-xs mt-1">
                      {t.cpu} CPU · {t.memory} RAM · {t.disk} disk · {t.image}
                    </div>
                    {typeof t.labels?.["ragnarok.zyvor.dev/hypervisor"] === "string" && (
                      <div className="flex flex-wrap gap-1 mt-2">
                        <span className="text-[10px] px-1.5 py-0.5 rounded bg-primary-700/25 text-primary-300 uppercase">
                          {String(t.labels["ragnarok.zyvor.dev/hypervisor"])}
                        </span>
                        {typeof t.labels["ragnarok.zyvor.dev/tee"] === "string" && (
                          <span className="text-[10px] px-1.5 py-0.5 rounded bg-emerald-900/30 text-emerald-300 uppercase">
                            {String(t.labels["ragnarok.zyvor.dev/tee"])}
                          </span>
                        )}
                      </div>
                    )}
                  </div>
                  <div className="flex items-center gap-3">
                    <button
                      type="button"
                      onClick={() => navigate(`/vms/create?template=${encodeURIComponent(t.id)}`)}
                      className="text-primary-400 hover:text-primary-300 text-sm"
                    >
                      Use in wizard
                    </button>
                  {canWrite && (
                    <button
                      type="button"
                      onClick={async () => {
                        try {
                          await deleteTemplate(t.id);
                          addToast("Template deleted", "success");
                          setTemplates(await getTemplates());
                        } catch {
                          addToast("Delete failed", "error");
                        }
                      }}
                      className="text-red-400 hover:text-red-300 text-sm"
                    >
                      Delete
                    </button>
                  )}
                  </div>
                </div>
              ))
            )}
          </div>
          </SectionCard>
        </div>
      )}

      {!loading && tab === "clusters" && (
        <div className="space-y-6">
          {canManageCluster && (
            <SectionCard
              title="Register cluster"
              description="Add a remote cluster for multi-cluster VM operations."
              icon={<Cloud className="h-4 w-4" />}
            >
            <div className="space-y-3">
              <div className="grid sm:grid-cols-2 gap-3">
                <input
                  placeholder="Name"
                  value={clusterForm.name}
                  onChange={(e) => setClusterForm((f) => ({ ...f, name: e.target.value }))}
                  className="input-field text-sm"
                />
                <input
                  placeholder="API server URL"
                  value={clusterForm.api_server_url}
                  onChange={(e) => setClusterForm((f) => ({ ...f, api_server_url: e.target.value }))}
                  className="input-field text-sm"
                />
                <input
                  placeholder="Description (optional)"
                  value={clusterForm.description}
                  onChange={(e) => setClusterForm((f) => ({ ...f, description: e.target.value }))}
                  className="input-field text-sm sm:col-span-2"
                />
                <input
                  placeholder="Kubeconfig path on API server (e.g. /etc/ragnarok/kubeconfigs/prod.yaml)"
                  value={clusterForm.kubeconfig_path}
                  onChange={(e) => setClusterForm((f) => ({ ...f, kubeconfig_path: e.target.value }))}
                  className="input-field text-xs font-mono sm:col-span-2"
                />
              </div>
              <p className="text-xs text-slate-500">
                Mount kubeconfig files into the Ragnarok API pod and reference their path here for
                multi-cluster VM operations.
              </p>
              <button
                type="button"
                onClick={() => void onRegisterCluster()}
                className="px-4 py-2 rounded-lg bg-primary-600 text-white text-sm hover:bg-primary-500"
              >
                Register
              </button>
            </div>
            </SectionCard>
          )}
          <SectionCard
            title="Registered clusters"
            description="Health and connectivity for each registered target."
            icon={<Cloud className="h-4 w-4" />}
          >
          <div className="divide-y divide-slate-700/40">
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
                    {clusterHealth[c.id] && (
                      <div className="text-xs mt-2 flex flex-wrap gap-2">
                        <span
                          className={
                            clusterHealth[c.id].reachable
                              ? "text-green-400"
                              : "text-red-400"
                          }
                        >
                          {clusterHealth[c.id].reachable ? "Reachable" : "Unreachable"}
                        </span>
                        {clusterHealth[c.id].reachable && (
                          <>
                            <span className="text-slate-500">
                              {clusterHealth[c.id].node_count} nodes
                            </span>
                            <span className="text-slate-500">
                              KubeVirt {clusterHealth[c.id].kubevirt_detected ? "OK" : "not detected"}
                            </span>
                          </>
                        )}
                      </div>
                    )}
                  </div>
                  {canManageCluster && (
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
          </SectionCard>
        </div>
      )}

      {!loading && tab === "policies" && (
        <div className="space-y-3">
          <div className={`${SURFACE_PANEL_CLASS} flex items-center gap-2 !p-4`}>
            <input
              placeholder="Namespace (empty = default from server)"
              value={polNs}
              onChange={(e) => setPolNs(e.target.value)}
              className="flex-1 input-field text-sm"
            />
            <button
              type="button"
              onClick={() => void loadTab()}
              className="btn-secondary text-sm"
            >
              Reload
            </button>
          </div>
          <SectionCard
            title="Network policies"
            description="Kubernetes NetworkPolicy resources in the selected namespace."
            icon={<Network className="h-4 w-4" />}
          >
          <div className="divide-y divide-slate-700/40">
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
          </SectionCard>
        </div>
      )}

      {!loading && tab === "mesh" && (
        overview ? (
        <div className="space-y-4">
          <div className={`${SURFACE_PANEL_CLASS} flex flex-wrap items-end gap-2 !p-4`}>
            <div className="flex-1 min-w-[12rem]">
              <label htmlFor="mesh-prom-ns" className="block text-xs text-slate-500 mb-1">
                Prometheus aggregates — namespace filter (optional)
              </label>
              <input
                id="mesh-prom-ns"
                placeholder="e.g. default (empty = cluster-wide)"
                value={meshAggNs}
                onChange={(e) => setMeshAggNs(e.target.value)}
                className="w-full input-field text-sm"
              />
            </div>
            <button
              type="button"
              onClick={() => void loadTab()}
              className="btn-secondary text-sm"
            >
              Reload metrics
            </button>
          </div>
          <SectionCard
            title="Service mesh detection"
            description="Heuristic namespace scans for Istio and Linkerd."
            icon={<Radar className="h-4 w-4" />}
          >
          <div className="grid gap-4 md:grid-cols-2">
            <div className="card-surface p-4">
              <h2 className="mb-2 text-sm font-semibold text-white">Istio (heuristic)</h2>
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
            <div className="card-surface p-4">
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
          </SectionCard>
          <SectionCard
            title="Network observability"
            description="Prometheus queries and suggested metrics."
            icon={<Network className="h-4 w-4" />}
          >
          <div className="card-surface p-4">
            <h2 className="mb-2 text-sm font-semibold text-white">Overview</h2>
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
          </SectionCard>
          {netAggregates ? (
            <SectionCard
              title="Prometheus aggregates"
              description={`Filter: ${netAggregates.namespace_filter ?? "cluster-wide"}`}
              icon={<Gauge className="h-4 w-4" />}
            >
            <div className="space-y-4">
              <p className="text-xs text-slate-500">{netAggregates.notes}</p>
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
            </SectionCard>
          ) : (
            <p className="text-slate-500 text-xs">
              Live Prometheus aggregates unavailable (check server logs or Prometheus URL in config).
            </p>
          )}
        </div>
        ) : (
          <SectionCard
            title="Service mesh"
            description="Observability overview did not return data."
            icon={<Radar className="h-4 w-4" />}
          >
          <p className="text-sm text-slate-400">
            Try Refresh, or verify the cluster API and Prometheus configuration.
          </p>
          </SectionCard>
        )
      )}

      {!loading && tab === "backups" && (
        <div className="space-y-4">
          {canWrite && (
            <SectionCard
              title="New backup policy"
              description="S3/MinIO target metadata stored in Ragnarok; Velero executes scheduled backups."
              icon={<Shield className="h-4 w-4" />}
            >
            <div className="space-y-3">
              <div className="grid sm:grid-cols-2 gap-3">
                <input
                  placeholder="Policy name"
                  value={backupForm.name}
                  onChange={(e) => setBackupForm((f) => ({ ...f, name: e.target.value }))}
                  className="input-field text-sm"
                />
                <input
                  placeholder="Target namespace"
                  value={backupForm.namespace}
                  onChange={(e) => setBackupForm((f) => ({ ...f, namespace: e.target.value }))}
                  className="input-field text-sm"
                />
                <input
                  placeholder="S3 endpoint (https://minio:9000)"
                  value={backupForm.s3_endpoint}
                  onChange={(e) => setBackupForm((f) => ({ ...f, s3_endpoint: e.target.value }))}
                  className="input-field text-sm sm:col-span-2"
                />
                <input
                  placeholder="Bucket"
                  value={backupForm.s3_bucket}
                  onChange={(e) => setBackupForm((f) => ({ ...f, s3_bucket: e.target.value }))}
                  className="input-field text-sm"
                />
                <input
                  placeholder="Cron schedule"
                  value={backupForm.schedule_cron}
                  onChange={(e) => setBackupForm((f) => ({ ...f, schedule_cron: e.target.value }))}
                  className="input-field text-sm"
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
            </SectionCard>
          )}
          <SectionCard
            title="Backup policies"
            description="Scheduled S3 backup policies registered in Ragnarok."
            icon={<Shield className="h-4 w-4" />}
          >
          <div className="divide-y divide-slate-700/40">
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
                  <div className="flex gap-2">
                    {canWrite && (
                      <button
                        type="button"
                        className="text-xs text-primary-400 hover:text-primary-300"
                        onClick={async () => {
                          try {
                            const r = await triggerBackupPolicy(b.id);
                            addToast(`Velero backup started: ${r.backup_name}`, "success");
                          } catch {
                            addToast("Trigger failed (is Velero installed?)", "error");
                          }
                        }}
                      >
                        Run now
                      </button>
                    )}
                    {canManageCluster && (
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
                </div>
              ))
            )}
          </div>
          </SectionCard>
          {veleroBackups.length > 0 && (
            <SectionCard
              title="Velero backups"
              description="Backup objects discovered in the cluster."
              icon={<Camera className="h-4 w-4" />}
            >
            <div>
              <div className="divide-y divide-primary-700/10">
                {veleroBackups.map((v) => (
                  <div key={v.name} className="px-4 py-3 flex flex-wrap justify-between items-center gap-2 text-sm">
                    <span className="text-white font-mono">{v.name}</span>
                    <div className="flex items-center gap-2">
                      <span className="text-slate-500">{v.phase ?? "—"}</span>
                      {canWrite && v.phase === "Completed" && (
                        <button
                          type="button"
                          className="text-xs text-primary-400 hover:text-primary-300"
                          onClick={async () => {
                            if (!confirm(`Restore from Velero backup ${v.name}?`)) return;
                            try {
                              const res = await restoreVeleroBackup({ backup_name: v.name });
                              addToast(`Restore started: ${res.restore_name}`, "success");
                            } catch {
                              addToast("Velero restore failed", "error");
                            }
                          }}
                        >
                          Restore
                        </button>
                      )}
                    </div>
                  </div>
                ))}
              </div>
            </div>
            </SectionCard>
          )}
        </div>
      )}

      {!loading && tab === "snapshots" && (
        <div className="space-y-4">
          {canWrite && (
            <SectionCard
              title="New snapshot schedule"
              description="Cron uses UTC; the API worker creates KubeVirt snapshots on schedule."
              icon={<Camera className="h-4 w-4" />}
            >
            <div className="space-y-3">
              <div className="grid sm:grid-cols-2 gap-3">
                <input
                  placeholder="VM name"
                  value={scheduleForm.vm_name}
                  onChange={(e) => setScheduleForm((f) => ({ ...f, vm_name: e.target.value }))}
                  className="input-field text-sm"
                />
                <input
                  placeholder="Namespace"
                  value={scheduleForm.namespace}
                  onChange={(e) => setScheduleForm((f) => ({ ...f, namespace: e.target.value }))}
                  className="input-field text-sm"
                />
                <input
                  placeholder="Cron (e.g. 0 2 * * *)"
                  value={scheduleForm.cron_expression}
                  onChange={(e) =>
                    setScheduleForm((f) => ({ ...f, cron_expression: e.target.value }))
                  }
                  className="input-field text-sm"
                />
                <input
                  type="number"
                  min={1}
                  max={100}
                  placeholder="Retention count"
                  value={scheduleForm.retention_count}
                  onChange={(e) =>
                    setScheduleForm((f) => ({
                      ...f,
                      retention_count: Number(e.target.value) || 3,
                    }))
                  }
                  className="input-field text-sm"
                />
              </div>
              <button
                type="button"
                onClick={() => void onCreateSchedule()}
                className="px-4 py-2 rounded-lg bg-primary-600 text-white text-sm hover:bg-primary-500"
              >
                Save schedule
              </button>
            </div>
            </SectionCard>
          )}
          <SectionCard
            title="Snapshot schedules"
            description="Cron-driven KubeVirt snapshot jobs per VM."
            icon={<Camera className="h-4 w-4" />}
          >
          <div className="divide-y divide-slate-700/40">
            {schedules.length === 0 ? (
              <p className="p-6 text-slate-400 text-sm">No snapshot schedules.</p>
            ) : (
              schedules.map((s) => (
                <div
                  key={s.id}
                  className="p-4 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-2"
                >
                  <div>
                    <div className="text-white text-sm font-medium">
                      {s.namespace}/{s.vm_name}
                    </div>
                    <div className="text-slate-500 text-xs mt-1">
                      {s.cron_expression} · keep {s.retention_count}
                      {s.last_run && ` · last: ${s.last_run}`}
                    </div>
                  </div>
                  {canManageCluster && (
                    <button
                      type="button"
                      className="text-xs text-red-400 hover:text-red-300 inline-flex items-center gap-1"
                      onClick={async () => {
                        if (!confirm(`Delete schedule for ${s.vm_name}?`)) return;
                        try {
                          await deleteSnapshotSchedule(s.id);
                          setSchedules(await getSnapshotSchedules());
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
          </SectionCard>
        </div>
      )}

      {!loading && tab === "quotas" && (
        <div className="space-y-4">
          {gpuPoolUsage !== null && (
            <p className="text-sm text-slate-400">
              Current GPU confidential pool workloads (cluster):{" "}
              <span className="font-medium text-white">{gpuPoolUsage}</span>
            </p>
          )}
          {canManageQuotas && (
            <SectionCard
              title="Resource quota"
              description="Enforced on VM create when scope matches namespace or user."
              icon={<Gauge className="h-4 w-4" />}
            >
            <div className="space-y-3">
              <div className="grid sm:grid-cols-2 gap-3">
                <select
                  value={quotaForm.scope_type}
                  onChange={(e) =>
                    setQuotaForm((f) => ({
                      ...f,
                      scope_type: e.target.value as "namespace" | "user",
                    }))
                  }
                  className="input-field text-sm"
                >
                  <option value="namespace">namespace</option>
                  <option value="user">user</option>
                </select>
                <input
                  placeholder="Scope value (namespace name or username)"
                  value={quotaForm.scope_value}
                  onChange={(e) => setQuotaForm((f) => ({ ...f, scope_value: e.target.value }))}
                  className="input-field text-sm"
                />
                <input
                  placeholder="Max VMs"
                  value={quotaForm.max_vms}
                  onChange={(e) => setQuotaForm((f) => ({ ...f, max_vms: e.target.value }))}
                  className="input-field text-sm"
                />
                <input
                  placeholder="Max CPU cores"
                  value={quotaForm.max_cpu_cores}
                  onChange={(e) => setQuotaForm((f) => ({ ...f, max_cpu_cores: e.target.value }))}
                  className="input-field text-sm"
                />
                <input
                  placeholder="Max memory (GB)"
                  value={quotaForm.max_memory_gb}
                  onChange={(e) => setQuotaForm((f) => ({ ...f, max_memory_gb: e.target.value }))}
                  className="input-field text-sm"
                />
                <input
                  placeholder="Max SEV-SNP VMs"
                  value={quotaForm.max_snp_vms}
                  onChange={(e) => setQuotaForm((f) => ({ ...f, max_snp_vms: e.target.value }))}
                  className="input-field text-sm"
                />
                <input
                  placeholder="Max confidential vCPU"
                  value={quotaForm.max_confidential_vcpu}
                  onChange={(e) =>
                    setQuotaForm((f) => ({ ...f, max_confidential_vcpu: e.target.value }))
                  }
                  className="input-field text-sm"
                />
                <input
                  placeholder="Max GPU confidential pods"
                  value={quotaForm.max_gpu_confidential_pods}
                  onChange={(e) =>
                    setQuotaForm((f) => ({ ...f, max_gpu_confidential_pods: e.target.value }))
                  }
                  className="input-field text-sm sm:col-span-2"
                />
              </div>
              <button
                type="button"
                onClick={() => void onCreateQuota()}
                className="px-4 py-2 rounded-lg bg-primary-600 text-white text-sm hover:bg-primary-500"
              >
                Create quota
              </button>
            </div>
            </SectionCard>
          )}
          {!canManageQuotas && (
            <p className="text-sm text-slate-500">You need quota_manage permission to create or delete quotas.</p>
          )}
          <SectionCard
            title="Defined quotas"
            description="Namespace and user scoped resource limits."
            icon={<Gauge className="h-4 w-4" />}
          >
          <div className="divide-y divide-slate-700/40">
            {quotas.length === 0 ? (
              <p className="p-6 text-slate-400 text-sm">No quotas defined.</p>
            ) : (
              quotas.map((q) => (
                <div
                  key={q.id}
                  className="p-4 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-2"
                >
                  <div>
                    <div className="text-white text-sm font-medium">
                      {q.scope_type}: {q.scope_value}
                    </div>
                    <div className="text-slate-500 text-xs mt-1">
                      VMs {q.max_vms ?? "∞"} · CPU {q.max_cpu_cores ?? "∞"} · RAM{" "}
                      {q.max_memory_gb != null ? `${q.max_memory_gb}Gi` : "∞"}
                      {q.max_snp_vms != null && ` · SNP VMs ${q.max_snp_vms}`}
                      {q.max_confidential_vcpu != null && ` · conf vCPU ${q.max_confidential_vcpu}`}
                    </div>
                  </div>
                  {canManageQuotas && (
                    <button
                      type="button"
                      className="text-xs text-red-400 hover:text-red-300 inline-flex items-center gap-1"
                      onClick={async () => {
                        if (!confirm(`Delete quota for ${q.scope_value}?`)) return;
                        try {
                          await deleteQuota(q.id);
                          setQuotas(await listQuotas());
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
          </SectionCard>
        </div>
      )}

      {!loading && tab === "gitops" && (
        <div className="space-y-4">
          {canEditGitops && (
            <SectionCard
              title="Register Git repository"
              description="Connect Flux or Argo CD repositories for GitOps sync."
              icon={<GitBranch className="h-4 w-4" />}
            >
            <div className="space-y-3">
              <div className="grid sm:grid-cols-2 gap-3">
                <input
                  placeholder="Name"
                  value={gitForm.name}
                  onChange={(e) => setGitForm((f) => ({ ...f, name: e.target.value }))}
                  className="input-field text-sm"
                />
                <select
                  value={gitForm.tool}
                  onChange={(e) =>
                    setGitForm((f) => ({ ...f, tool: e.target.value as "flux" | "argocd" }))
                  }
                  className="input-field text-sm"
                >
                  <option value="flux">Flux</option>
                  <option value="argocd">Argo CD</option>
                </select>
                <input
                  placeholder="Repository URL"
                  value={gitForm.repo_url}
                  onChange={(e) => setGitForm((f) => ({ ...f, repo_url: e.target.value }))}
                  className="input-field text-sm sm:col-span-2"
                />
                <input
                  placeholder="Branch"
                  value={gitForm.branch}
                  onChange={(e) => setGitForm((f) => ({ ...f, branch: e.target.value }))}
                  className="input-field text-sm"
                />
                <input
                  placeholder="Git token (private repos, optional)"
                  type="password"
                  value={gitForm.auth_token}
                  onChange={(e) => setGitForm((f) => ({ ...f, auth_token: e.target.value }))}
                  className="input-field text-sm sm:col-span-2"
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
            </SectionCard>
          )}
          <SectionCard
            title="GitOps repositories"
            description="Flux and Argo CD sync status, manifests, and drift."
            icon={<GitBranch className="h-4 w-4" />}
          >
          <div className="divide-y divide-slate-700/40">
            {gitops.length === 0 ? (
              <p className="p-6 text-slate-400 text-sm">No GitOps repositories.</p>
            ) : (
              gitops.map((g) => (
                <div key={g.id} className="p-4 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-2">
                  <div>
                    <div className="text-white text-sm font-medium">{g.name}</div>
                    <div className="text-slate-500 text-xs mt-1 break-all">
                      {g.tool} · {g.repo_url} @ {g.branch}
                      {g.last_sync_status && (
                        <span className="block text-slate-600 mt-0.5">
                          Sync: {g.last_sync_status}
                        </span>
                      )}
                      {gitopsLogs[g.id]?.length > 0 && (
                        <ul className="mt-2 space-y-1 text-slate-600">
                          {gitopsLogs[g.id].slice(0, 3).map((e) => (
                            <li key={e.id} className="font-mono text-[10px]">
                              {e.created_at.slice(0, 19)} — {e.status}
                              {e.message ? ` (${e.message})` : ""}
                            </li>
                          ))}
                        </ul>
                      )}
                    </div>
                  </div>
                  <div className="flex gap-2 shrink-0">
                    {canWrite && (
                      <button
                        type="button"
                        className="text-xs text-primary-400 hover:text-primary-300 inline-flex items-center gap-1"
                        onClick={async () => {
                          try {
                            const r = await refreshGitopsSyncStatus(g.id);
                            setGitops(await getGitopsRepositories());
                            const log = await getGitopsSyncLog(g.id);
                            setGitopsLogs((prev) => ({ ...prev, [g.id]: log }));
                            addToast(`Sync: ${r.last_sync_status}`, "success");
                          } catch {
                            addToast("Sync probe failed (Flux/Argo installed?)", "error");
                          }
                        }}
                      >
                        <RefreshCw className="h-3.5 w-3.5" />
                        Refresh
                      </button>
                    )}
                    {canWrite && (
                      <button
                        type="button"
                        className="text-xs text-slate-400 hover:text-slate-300"
                        onClick={async () => {
                          try {
                            const d = await getGitopsDrift(g.id);
                            addToast(
                              `Drift: ${d.only_in_git.length} git-only, ${d.only_in_cluster.length} cluster-only, ${d.in_sync.length} in sync`,
                              "success",
                            );
                          } catch {
                            addToast("Drift check failed", "error");
                          }
                        }}
                      >
                        Drift
                      </button>
                    )}
                    {canWrite && (
                      <button
                        type="button"
                        className="text-xs text-amber-400 hover:text-amber-300"
                        onClick={async () => {
                          try {
                            const m = await getGitopsManifests(g.id);
                            addToast(`Found ${m.length} VM manifest(s) in repo`, "success");
                          } catch {
                            addToast("Scan manifests failed", "error");
                          }
                        }}
                      >
                        Scan VMs
                      </button>
                    )}
                    {canWrite && (
                      <button
                        type="button"
                        className="text-xs text-green-400 hover:text-green-300"
                        onClick={async () => {
                          if (!confirm(`Reconcile VMs from Git for ${g.name}?`)) return;
                          try {
                            const r = await reconcileGitopsRepository(g.id, false);
                            addToast(
                              `Reconcile: ${r.applied} applied, ${r.errors.length} errors`,
                              r.errors.length ? "error" : "success",
                            );
                          } catch {
                            addToast("Git reconcile failed", "error");
                          }
                        }}
                      >
                        Reconcile
                      </button>
                    )}
                    {canManageCluster && (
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
                </div>
              ))
            )}
          </div>
          </SectionCard>
        </div>
      )}

      {!loading && tab === "grafana" && authCfg && (
        <SectionCard
          title="Grafana dashboard"
          description="Embedded Grafana when GRAFANA_URL is configured on the API server."
          icon={<Boxes className="h-4 w-4" />}
        >
        <div className="space-y-3">
          <p className="text-sm text-slate-400">
            Prometheus URL from config:{" "}
            <span className="break-all text-white">{authCfg.prometheus_url}</span>
          </p>
          {authCfg.grafana_url ? (
            <div className="h-[min(70vh,640px)] overflow-hidden rounded-lg border border-primary-700/20 bg-black/40">
              <iframe
                title="Grafana"
                src={authCfg.grafana_url}
                className="h-full min-h-[480px] w-full border-0"
                sandbox="allow-same-origin allow-scripts allow-forms"
              />
            </div>
          ) : (
            <p className="text-sm text-slate-500">Grafana URL not configured.</p>
          )}
        </div>
        </SectionCard>
      )}
    </div>
  );
}
