import axios from "axios";
import type {
  VirtualMachine,
  VmListResponse,
  CreateVmRequest,
  PaginationParams,
  PaginatedResponse,
  Network,
  Volume,
  VmMetrics,
  ClusterMetrics,
  StateIntelligence,
  RootCauseAnalysis,
  TopologyGraph,
  MigrationDetail,
  MigrationSummary,
  ChangeHistory,
  DriftReport,
  BulkActionRequest,
  BulkActionResult,
  SecurityReport,
  ClusterSecurityReport,
  VmYamlResponse,
  VmPodDetails,
  CapacityForecast,
  IncidentReport,
  GuestInfo,
  NetworkDiagnostics,
  StorageIntelligence,
  Plugin,
  PluginRegistration,
  K8sEvent,
  AuthConfig,
  VmTemplate,
  ClusterInfo,
  NetworkPolicySummary,
  NetworkObservabilityAggregates,
  ObservabilityOverview,
  BackupPolicy,
  GitopsRepository,
} from "@/types";
import { AUTH_STORAGE_KEY, useAuthStore } from "@/stores/auth";

// Use relative URL by default so requests go through the nginx reverse proxy.
// Override with VITE_API_URL for local development (e.g., VITE_API_URL=http://localhost:5010).
const API_URL = import.meta.env.VITE_API_URL || "";

const api = axios.create({
  baseURL: `${API_URL}/api/v1`,
  timeout: 30000,
  headers: {
    "Content-Type": "application/json",
  },
});

// Inject auth token into every request (except refresh, which doesn't need it)
api.interceptors.request.use((config) => {
  // Don't inject (potentially expired) token into refresh requests
  if (config.url?.includes("/auth/refresh")) {
    return config;
  }
  const stored = sessionStorage.getItem(AUTH_STORAGE_KEY);
  if (stored) {
    try {
      const parsed = JSON.parse(stored);
      const token = parsed?.state?.token;
      if (typeof token === "string" && token) {
        config.headers.Authorization = `Bearer ${token}`;
      }
    } catch {
      // Corrupted storage -- remove it so we don't retry on every request
      sessionStorage.removeItem(AUTH_STORAGE_KEY);
    }
  }
  return config;
});

// Handle 401 responses: try token refresh, then redirect to login
let isRefreshing = false;
let failedQueue: Array<{
  resolve: (token: string) => void;
  reject: (error: unknown) => void;
}> = [];
let lastRefreshTime = 0;
let refreshAttempts = 0;

const processQueue = (error: unknown, token: string | null) => {
  failedQueue.forEach((prom) => {
    if (token) prom.resolve(token);
    else prom.reject(error);
  });
  failedQueue = [];
};

api.interceptors.response.use(
  (response) => response,
  async (error) => {
    const originalRequest = error.config;

    if (error.response?.status === 401 && !originalRequest._retry) {
      // Try to refresh the token
      const stored = sessionStorage.getItem(AUTH_STORAGE_KEY);
      let refreshToken: string | null = null;
      if (stored) {
        try {
          refreshToken = JSON.parse(stored).state?.refreshToken ?? null;
        } catch {
          // Corrupted storage
        }
      }

      if (refreshToken && !originalRequest.url?.includes("/auth/")) {
        if (isRefreshing) {
          // Queue this request while refresh is in progress
          return new Promise((resolve, reject) => {
            failedQueue.push({
              resolve: (token: string) => {
                originalRequest.headers.Authorization = `Bearer ${token}`;
                originalRequest._retry = true;
                resolve(api(originalRequest));
              },
              reject,
            });
          });
        }

        // Rate-limit refresh attempts to prevent infinite loops
        const now = Date.now();
        if (now - lastRefreshTime < 30000) {
          refreshAttempts++;
          if (refreshAttempts > 2) {
            // Too many refresh attempts, force logout
            useAuthStore.getState().logout();
            window.location.href = '/login';
            return Promise.reject(error);
          }
        } else {
          refreshAttempts = 0;
        }
        lastRefreshTime = now;

        originalRequest._retry = true;
        isRefreshing = true;

        try {
          const refreshPromise = api.post("/auth/refresh", {
            refresh_token: refreshToken,
          });
          // Add a timeout so a hung refresh endpoint doesn't block all requests indefinitely
          let timeoutId: ReturnType<typeof setTimeout>;
          const timeoutPromise = new Promise<never>((_, reject) => {
            timeoutId = setTimeout(() => reject(new Error("Token refresh timed out")), 10000);
          });
          const res = await Promise.race([refreshPromise, timeoutPromise]).finally(() =>
            clearTimeout(timeoutId),
          );
          const newToken = res.data.token;

          // Update stored token in both sessionStorage and Zustand store
          try {
            const current = JSON.parse(stored ?? "{}");
            if (current.state) {
              current.state.token = newToken;
              sessionStorage.setItem(AUTH_STORAGE_KEY, JSON.stringify(current));
            }
          } catch {
            // Storage was corrupted, clear it
            sessionStorage.removeItem(AUTH_STORAGE_KEY);
          }
          useAuthStore.getState().setToken(newToken);

          originalRequest.headers.Authorization = `Bearer ${newToken}`;
          processQueue(null, newToken);
          return api(originalRequest);
        } catch (refreshError) {
          processQueue(refreshError, null);
          useAuthStore.getState().logout();
          if (window.location.pathname !== "/login") {
            window.location.href = "/login";
          }
        } finally {
          isRefreshing = false;
        }
      } else {
        // No refresh token available
        useAuthStore.getState().logout();
        if (window.location.pathname !== "/login") {
          window.location.href = "/login";
        }
      }
    }
    return Promise.reject(error);
  },
);

// Auth
export const login = async (
  username: string,
  password: string,
): Promise<{ token: string; refresh_token: string; user: { id: string; username: string; email: string; role: string } }> => {
  const response = await api.post("/auth/login", { username, password });
  return response.data;
};

// VMs
export const getVms = async (
  params?: PaginationParams,
  signal?: AbortSignal,
): Promise<VmListResponse> => {
  const response = await api.get("/vms", { params, signal });
  return response.data;
};

export const getVm = async (id: string): Promise<VirtualMachine> => {
  const response = await api.get(`/vms/${id}`);
  return response.data;
};

export const createVm = async (
  data: CreateVmRequest,
): Promise<VirtualMachine> => {
  const response = await api.post("/vms", data);
  return response.data;
};

export const startVm = async (id: string): Promise<void> => {
  await api.post(`/vms/${id}/start`);
};

export const stopVm = async (id: string, force = false): Promise<void> => {
  await api.post(`/vms/${id}/stop`, { force });
};

export const deleteVm = async (id: string): Promise<void> => {
  await api.delete(`/vms/${id}`);
};

export const restartVm = async (id: string): Promise<void> => {
  await api.post(`/vms/${id}/restart`);
};

export const pauseVm = async (id: string): Promise<void> => {
  await api.post(`/vms/${id}/pause`);
};

export const resumeVm = async (id: string): Promise<void> => {
  await api.post(`/vms/${id}/resume`);
};

export const snapshotVm = async (
  id: string,
  name: string,
): Promise<{ snapshot_id: string }> => {
  const response = await api.post(`/vms/${id}/snapshot`, { name });
  return response.data;
};

export const cloneVm = async (
  id: string,
  name: string,
): Promise<VirtualMachine> => {
  const response = await api.post(`/vms/${id}/clone`, { name });
  return response.data;
};

// Networks
export const getNetworks = async (
  params?: PaginationParams,
): Promise<PaginatedResponse<Network>> => {
  const response = await api.get("/networks", { params });
  return response.data;
};

// Storage
export const getVolumes = async (
  params?: PaginationParams,
): Promise<PaginatedResponse<Volume>> => {
  const response = await api.get("/storage/volumes", { params });
  return response.data;
};

export const createVolume = async (data: {
  name: string;
  size: string;
  storage_class: string;
  namespace?: string;
}): Promise<Volume> => {
  const response = await api.post("/storage/volumes", data);
  return response.data;
};

// Metrics
export const getVmMetrics = async (id: string): Promise<VmMetrics> => {
  const response = await api.get(`/vms/${id}/metrics`);
  return response.data;
};

export const getClusterMetrics = async (): Promise<ClusterMetrics> => {
  const response = await api.get("/metrics/cluster");
  return response.data;
};

// State Intelligence & Root Cause
export const getVmState = async (id: string): Promise<StateIntelligence> => {
  const response = await api.get(`/vms/${id}/state`);
  return response.data;
};

export const getRootCause = async (id: string): Promise<RootCauseAnalysis> => {
  const response = await api.get(`/vms/${id}/root-cause`);
  return response.data;
};

// Topology
export const getVmTopology = async (id: string): Promise<TopologyGraph> => {
  const response = await api.get(`/vms/${id}/topology`);
  return response.data;
};

export const getClusterTopology = async (): Promise<TopologyGraph> => {
  const response = await api.get("/topology");
  return response.data;
};

// Migrations
export const migrateVm = async (id: string): Promise<MigrationDetail> => {
  const response = await api.post(`/vms/${id}/migrate`);
  return response.data;
};

export const getMigrations = async (): Promise<MigrationSummary[]> => {
  const response = await api.get("/migrations");
  return response.data;
};

export const getMigration = async (name: string): Promise<MigrationDetail> => {
  const response = await api.get(`/migrations/${name}`);
  return response.data;
};

export const cancelMigration = async (name: string): Promise<void> => {
  await api.delete(`/migrations/${name}`);
};

// Change Tracking
export const getVmChanges = async (id: string): Promise<ChangeHistory> => {
  const response = await api.get(`/vms/${id}/changes`);
  return response.data;
};

export const getVmDrift = async (id: string): Promise<DriftReport> => {
  const response = await api.get(`/vms/${id}/drift`);
  return response.data;
};

export const setVmBaseline = async (id: string): Promise<void> => {
  await api.post(`/vms/${id}/baseline`);
};

// Bulk Operations
export const bulkVmAction = async (data: BulkActionRequest): Promise<BulkActionResult> => {
  const response = await api.post("/vms/bulk", data);
  return response.data;
};

// Security
export const getVmSecurity = async (id: string): Promise<SecurityReport> => {
  const response = await api.get(`/vms/${id}/security`);
  return response.data;
};

export const getClusterSecurity = async (): Promise<ClusterSecurityReport> => {
  const response = await api.get("/security/report");
  return response.data;
};

// Dev mode
export const getVmYaml = async (id: string): Promise<VmYamlResponse> => {
  const response = await api.get(`/vms/${id}/yaml`);
  return response.data;
};

export const getVmPod = async (id: string): Promise<VmPodDetails> => {
  const response = await api.get(`/vms/${id}/pod`);
  return response.data;
};

// Capacity Planning
export const getCapacityForecast = async (): Promise<CapacityForecast> => {
  const response = await api.get("/metrics/capacity");
  return response.data;
};

// Incidents
export const getIncidents = async (): Promise<IncidentReport> => {
  const response = await api.get("/incidents");
  return response.data;
};

// Guest Agent
export const getVmGuestInfo = async (id: string): Promise<GuestInfo> => {
  const response = await api.get(`/vms/${id}/guest`);
  return response.data;
};

// Network Debug
export const getVmNetworkDebug = async (id: string): Promise<NetworkDiagnostics> => {
  const response = await api.get(`/vms/${id}/network-debug`);
  return response.data;
};

// Storage Intelligence
export const getVmStorageIntelligence = async (id: string): Promise<StorageIntelligence> => {
  const response = await api.get(`/vms/${id}/storage-intelligence`);
  return response.data;
};

// Plugins
export const getPlugins = async (
  params?: PaginationParams,
): Promise<PaginatedResponse<Plugin>> => {
  const response = await api.get("/plugins", { params });
  return response.data;
};

export const getPlugin = async (id: string): Promise<Plugin> => {
  const response = await api.get(`/plugins/${id}`);
  return response.data;
};

export const registerPlugin = async (data: PluginRegistration): Promise<Plugin> => {
  const response = await api.post("/plugins", data);
  return response.data;
};

export const unregisterPlugin = async (id: string): Promise<void> => {
  await api.delete(`/plugins/${id}`);
};

export const togglePlugin = async (id: string, enabled: boolean): Promise<Plugin> => {
  const response = await api.post(`/plugins/${id}/toggle`, { enabled });
  return response.data;
};

// VM Events
export const getVmEvents = async (id: string): Promise<K8sEvent[]> => {
  const response = await api.get(`/vms/${id}/events`);
  return response.data;
};

// Public auth / observability config (no bearer required)
export const getAuthConfig = async (): Promise<AuthConfig> => {
  const base = import.meta.env.VITE_API_URL || "";
  const res = await fetch(`${base}/api/v1/auth/config`);
  if (!res.ok) {
    throw new Error(`auth config failed: ${res.status}`);
  }
  return res.json();
};

// Templates
export const getTemplates = async (): Promise<VmTemplate[]> => {
  const response = await api.get("/templates");
  return response.data;
};

// Clusters (read: any authenticated user; write: admin in UI)
export const getClusters = async (): Promise<ClusterInfo[]> => {
  const response = await api.get("/clusters");
  return response.data;
};

export const getCluster = async (id: string): Promise<ClusterInfo> => {
  const response = await api.get(`/clusters/${id}`);
  return response.data;
};

export const registerCluster = async (data: {
  name: string;
  description?: string;
  api_server_url: string;
  kubeconfig_path?: string;
  is_default?: boolean;
}): Promise<ClusterInfo> => {
  const response = await api.post("/clusters", data);
  return response.data;
};

export const deleteCluster = async (id: string): Promise<void> => {
  await api.delete(`/clusters/${id}`);
};

// Network policies & observability
export const getNetworkPolicies = async (namespace?: string): Promise<NetworkPolicySummary[]> => {
  const response = await api.get("/network-policies", { params: { namespace } });
  return response.data;
};

export const getObservabilityOverview = async (): Promise<ObservabilityOverview> => {
  const response = await api.get("/observability/overview");
  return response.data;
};

export const getNetworkObservabilityAggregates = async (
  namespace?: string,
): Promise<NetworkObservabilityAggregates> => {
  const response = await api.get("/network-observability/aggregates", {
    params: namespace ? { namespace } : undefined,
  });
  return response.data;
};

// Backup policies (S3/MinIO targets + Velero hints)
export const getBackupPolicies = async (): Promise<BackupPolicy[]> => {
  const response = await api.get("/backups/policies");
  return response.data;
};

export const createBackupPolicy = async (data: {
  name: string;
  description?: string;
  vm_selector?: string;
  namespace?: string;
  s3_endpoint: string;
  s3_bucket: string;
  s3_region?: string;
  schedule_cron: string;
  retention_days?: number;
}): Promise<BackupPolicy> => {
  const response = await api.post("/backups/policies", data);
  return response.data;
};

export const deleteBackupPolicy = async (id: string): Promise<void> => {
  await api.delete(`/backups/policies/${id}`);
};

export const getBackupPolicyManifestHint = async (
  id: string,
): Promise<{ policy_id: string; velero_backup_example: unknown; notes: string }> => {
  const response = await api.get(`/backups/policies/${id}/manifest-hint`);
  return response.data;
};

// GitOps repositories
export const getGitopsRepositories = async (): Promise<GitopsRepository[]> => {
  const response = await api.get("/gitops/repositories");
  return response.data;
};

export const createGitopsRepository = async (data: {
  name: string;
  repo_url: string;
  branch?: string;
  path?: string;
  cluster_id?: string;
  tool?: "flux" | "argocd";
}): Promise<GitopsRepository> => {
  const response = await api.post("/gitops/repositories", data);
  return response.data;
};

export const deleteGitopsRepository = async (id: string): Promise<void> => {
  await api.delete(`/gitops/repositories/${id}`);
};

export default api;
