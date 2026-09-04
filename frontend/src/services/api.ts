// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import axios from "axios";
import type {
  VirtualMachine,
  VmListResponse,
  CreateVmRequest,
  SshKey,
  AttestationStatus,
  ExplainReport,
  NetworkTrustScore,
  AttestGatedSecretStatus,
  TeeCapabilities,
  SovereignConfig,
  MeasuredImageManifest,
  CompositeStatus,
  ConfidentialVmSpec,
  PlacementResult,
  PreflightResult,
  TrustEvaluateResult,
  TrustEnforceResult,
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
  ClusterIntelligenceForecast,
  CopilotResponse,
  ExplainableRecommendation,
  FederationSummary,
  IncidentGraph,
  IncidentReport,
  MigrationRiskAssessment,
  TwinSimulationResult,
  GuestInfo,
  GuestkitAgentState,
  GuestkitActionRequest,
  GuestkitActionAuditEntry,
  NetworkDiagnostics,
  StorageIntelligence,
  Plugin,
  PluginRegistration,
  K8sEvent,
  AuthConfig,
  VmTemplate,
  ClusterInfo,
  NetworkPolicySummary,
  SecurityGroup,
  SecurityGroupRule,
  SecurityGroupCapabilities,
  CreateSecurityGroupRequest,
  CreateRuleRequest,
  VmExposureSpec,
  VmExposureStatus,
  NetworkObservabilityAggregates,
  ObservabilityOverview,
  BackupPolicy,
  GitopsRepository,
} from "@/types";
import { redirectToLogin } from "@/auth/redirectToLogin";
import { performLogout } from "@/auth/session";
import { AUTH_STORAGE_KEY, useAuthStore } from "@/stores/auth";
import { useClusterStore } from "@/stores/cluster";
import { useToastStore } from "@/stores/toast";
import { getApiErrorMessage } from "@/utils/apiError";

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
  const clusterId = useClusterStore.getState().selectedClusterId;
  if (clusterId) {
    config.headers["X-Cluster-Id"] = clusterId;
  }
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
            performLogout();
            redirectToLogin("session_expired");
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
          performLogout();
          redirectToLogin("session_expired");
        } finally {
          isRefreshing = false;
        }
      } else if (originalRequest.url?.includes("/auth/refresh")) {
        // Proactive refresh (session extend) — caller shows UI feedback
        return Promise.reject(error);
      } else {
        // No refresh token available
        performLogout();
        redirectToLogin("session_expired");
      }
    }

    if (error.response?.status === 403) {
      const msg = getApiErrorMessage(error, "You do not have permission for this action.");
      useToastStore.getState().addToast(msg, "error");
    }

    return Promise.reject(error);
  },
);

// Auth
export const login = async (
  username: string,
  password: string,
  mfaCode?: string,
): Promise<{ token: string; refresh_token: string; user: { id: string; username: string; email: string; role: string } }> => {
  const response = await api.post("/auth/login", {
    username,
    password,
    mfa_code: mfaCode || undefined,
  });
  return response.data;
};

export type NamespaceListItem = { name: string; status: string };

export const listNamespaces = async (): Promise<{
  items: NamespaceListItem[];
  scoped: boolean;
  default_namespace: string;
}> => {
  const response = await api.get("/namespaces");
  return response.data;
};

export type SessionRecord = {
  id: string;
  user_id: string;
  username: string;
  created_at: string;
  expires_at: string;
  revoked_at?: string | null;
  last_used_at?: string | null;
  client_ip: string;
  current?: boolean;
};

export const listSessions = async (username?: string): Promise<SessionRecord[]> => {
  const response = await api.get("/auth/sessions", {
    params: username ? { username } : undefined,
  });
  return response.data;
};

export const listUserSessions = async (username: string): Promise<SessionRecord[]> => {
  const response = await api.get(`/auth/sessions/user/${encodeURIComponent(username)}`);
  return response.data;
};

export const revokeSession = async (body: {
  session_id?: string;
  username?: string;
  revoke_all?: boolean;
}): Promise<void> => {
  await api.post("/auth/sessions/revoke", body);
};

export const getMfaStatus = async (): Promise<{
  mfa_enabled: boolean;
  backup_codes_remaining?: number;
}> => {
  const response = await api.get("/auth/mfa/status");
  return response.data;
};

export const generateMfaBackupCodes = async (code: string): Promise<{ codes: string[] }> => {
  const response = await api.post("/auth/mfa/backup-codes", { code });
  return response.data;
};

export type SecuritySettings = { require_mfa: boolean };

export const getSecuritySettings = async (): Promise<SecuritySettings> => {
  const response = await api.get("/settings/security");
  return response.data;
};

export const updateSecuritySettings = async (
  body: Partial<SecuritySettings>,
): Promise<SecuritySettings> => {
  const response = await api.put("/settings/security", body);
  return response.data;
};

export const setupMfa = async (): Promise<{ secret: string; otpauth_url: string }> => {
  const response = await api.post("/auth/mfa/setup");
  return response.data;
};

export const confirmMfa = async (code: string): Promise<void> => {
  await api.post("/auth/mfa/confirm", { code });
};

export const disableMfa = async (code: string): Promise<void> => {
  await api.post("/auth/mfa/disable", { code });
};

/** Proactively refresh the access token before it expires (session extend). */
export async function refreshAuthSession(): Promise<boolean> {
  const stored = sessionStorage.getItem(AUTH_STORAGE_KEY);
  if (!stored) return false;
  let refreshToken: string | null = null;
  try {
    refreshToken = JSON.parse(stored).state?.refreshToken ?? null;
  } catch {
    return false;
  }
  if (!refreshToken) return false;

  try {
    const res = await api.post("/auth/refresh", { refresh_token: refreshToken });
    const newToken = res.data?.token;
    if (typeof newToken !== "string" || !newToken) return false;

    const current = JSON.parse(stored);
    if (current.state) {
      current.state.token = newToken;
      sessionStorage.setItem(AUTH_STORAGE_KEY, JSON.stringify(current));
    }
    useAuthStore.getState().setToken(newToken);
    return true;
  } catch {
    return false;
  }
}

// VMs
export const getVms = async (
  params?: PaginationParams,
  signal?: AbortSignal,
): Promise<VmListResponse> => {
  const response = await api.get("/vms", { params, signal });
  return response.data;
};

export const getVm = async (id: string): Promise<VirtualMachine> => {
  const response = await api.get(`/vms/${encodeURIComponent(id)}`);
  return response.data;
};

export const createVm = async (
  data: CreateVmRequest,
): Promise<VirtualMachine> => {
  const response = await api.post("/vms", data);
  return response.data;
};

export const getSshKeys = async (): Promise<SshKey[]> => {
  const response = await api.get("/ssh-keys");
  return response.data;
};

export const createSshKey = async (data: {
  name: string;
  public_key: string;
}): Promise<SshKey> => {
  const response = await api.post("/ssh-keys", data);
  return response.data;
};

export const deleteSshKey = async (id: string): Promise<void> => {
  await api.delete(`/ssh-keys/${encodeURIComponent(id)}`);
};

export const startVm = async (id: string): Promise<void> => {
  await api.post(`/vms/${encodeURIComponent(id)}/start`);
};

export const stopVm = async (id: string, force = false): Promise<void> => {
  await api.post(`/vms/${encodeURIComponent(id)}/stop`, { force });
};

export const deleteVm = async (id: string): Promise<void> => {
  await api.delete(`/vms/${encodeURIComponent(id)}`);
};

export const restartVm = async (id: string): Promise<void> => {
  await api.post(`/vms/${encodeURIComponent(id)}/restart`);
};

export const pauseVm = async (id: string): Promise<void> => {
  await api.post(`/vms/${encodeURIComponent(id)}/pause`);
};

export const resumeVm = async (id: string): Promise<void> => {
  await api.post(`/vms/${encodeURIComponent(id)}/resume`);
};

export const snapshotVm = async (
  id: string,
  name: string,
): Promise<{ snapshot_id: string }> => {
  const response = await api.post(`/vms/${encodeURIComponent(id)}/snapshot`, { name });
  return response.data;
};

export const cloneVm = async (
  id: string,
  name: string,
): Promise<VirtualMachine> => {
  const response = await api.post(`/vms/${encodeURIComponent(id)}/clone`, { name });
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
  const response = await api.get(`/vms/${encodeURIComponent(id)}/metrics`);
  return response.data;
};

export const getClusterMetrics = async (): Promise<ClusterMetrics> => {
  const response = await api.get("/metrics/cluster");
  return response.data;
};

// State Intelligence & Root Cause
export const getVmState = async (id: string): Promise<StateIntelligence> => {
  const response = await api.get(`/vms/${encodeURIComponent(id)}/state`);
  return response.data;
};

export const getRootCause = async (id: string): Promise<RootCauseAnalysis> => {
  const response = await api.get(`/vms/${encodeURIComponent(id)}/root-cause`);
  return response.data;
};

// Topology
export const getVmTopology = async (id: string): Promise<TopologyGraph> => {
  const response = await api.get(`/vms/${encodeURIComponent(id)}/topology`);
  return response.data;
};

export const getClusterTopology = async (): Promise<TopologyGraph> => {
  const response = await api.get("/topology");
  return response.data;
};

// Migrations
export const migrateVm = async (id: string): Promise<MigrationDetail> => {
  const response = await api.post(`/vms/${encodeURIComponent(id)}/migrate`);
  return response.data;
};

export const migrationResourceId = (namespace: string, name: string): string =>
  `${namespace}/${name}`;

export const getMigrations = async (): Promise<MigrationSummary[]> => {
  const response = await api.get("/migrations", { params: { per_page: 500 } });
  const data = response.data as MigrationSummary[] | { items: MigrationSummary[] };
  return Array.isArray(data) ? data : data.items ?? [];
};

export const getMigration = async (id: string): Promise<MigrationDetail> => {
  const response = await api.get(`/migrations/${encodeURIComponent(id)}`);
  return response.data;
};

export const cancelMigration = async (id: string): Promise<void> => {
  await api.delete(`/migrations/${encodeURIComponent(id)}`);
};

// Change Tracking
export const getVmChanges = async (id: string): Promise<ChangeHistory> => {
  const response = await api.get(`/vms/${encodeURIComponent(id)}/changes`);
  return response.data;
};

export const getVmDrift = async (id: string): Promise<DriftReport> => {
  const response = await api.get(`/vms/${encodeURIComponent(id)}/drift`);
  return response.data;
};

export const setVmBaseline = async (id: string): Promise<void> => {
  await api.post(`/vms/${encodeURIComponent(id)}/baseline`);
};

// Bulk Operations
export const bulkVmAction = async (data: BulkActionRequest): Promise<BulkActionResult> => {
  const response = await api.post("/vms/bulk", data);
  return response.data;
};

// Security
export const getVmSecurity = async (id: string): Promise<SecurityReport> => {
  const response = await api.get(`/vms/${encodeURIComponent(id)}/security`);
  return response.data;
};

export const getClusterSecurity = async (): Promise<ClusterSecurityReport> => {
  const response = await api.get("/security/report");
  return response.data;
};

// Dev mode
export const getVmYaml = async (id: string): Promise<VmYamlResponse> => {
  const response = await api.get(`/vms/${encodeURIComponent(id)}/yaml`);
  return response.data;
};

export const getVmPod = async (id: string): Promise<VmPodDetails> => {
  const response = await api.get(`/vms/${encodeURIComponent(id)}/pod`);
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
  const response = await api.get(`/vms/${encodeURIComponent(id)}/guest`);
  return response.data;
};

// GuestKit push-based guest agent (FluxVM guest agent)
export const getGuestkitAgentState = async (
  id: string,
): Promise<GuestkitAgentState | null> => {
  const response = await api.get(`/vms/${encodeURIComponent(id)}/guestkit`);
  return response.data;
};

interface GuestkitDispatchResponse {
  request: GuestkitActionRequest;
  result: unknown;
}

export const requestGuestkitRestartUnit = async (
  agentId: string,
  unitName: string,
): Promise<GuestkitDispatchResponse> => {
  const response = await api.post(
    `/guestkit/agents/${encodeURIComponent(agentId)}/actions/restart-unit`,
    { unit_name: unitName },
  );
  return response.data;
};

export const requestGuestkitSupportBundle = async (
  agentId: string,
): Promise<GuestkitDispatchResponse> => {
  const response = await api.post(
    `/guestkit/agents/${encodeURIComponent(agentId)}/actions/support-bundle`,
  );
  return response.data;
};

export const approveGuestkitAction = async (id: string): Promise<void> => {
  await api.post(`/guestkit/actions/${encodeURIComponent(id)}/approve`);
};

export const rejectGuestkitAction = async (id: string): Promise<void> => {
  await api.post(`/guestkit/actions/${encodeURIComponent(id)}/reject`);
};

export const listGuestkitActionAudit = async (): Promise<
  GuestkitActionAuditEntry[]
> => {
  const response = await api.get(`/guestkit/actions/audit`);
  return response.data;
};

// Network Debug
export const getVmNetworkDebug = async (id: string): Promise<NetworkDiagnostics> => {
  const response = await api.get(`/vms/${encodeURIComponent(id)}/network-debug`);
  return response.data;
};

// Storage Intelligence
export const getVmStorageIntelligence = async (id: string): Promise<StorageIntelligence> => {
  const response = await api.get(`/vms/${encodeURIComponent(id)}/storage-intelligence`);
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
  const response = await api.get(`/vms/${encodeURIComponent(id)}/events`);
  return response.data;
};

// Public auth / observability config (no bearer required)
export const getMyPermissions = async (): Promise<{
  role: string;
  permissions: string[];
  allowed_namespaces: string[];
  extra_permissions: string[];
}> => {
  const response = await api.get("/auth/permissions");
  const data = response.data;
  const toStrings = (arr: unknown) =>
    Array.isArray(arr)
      ? arr.map((p) => (typeof p === "string" ? p : String(p)))
      : [];
  return {
    role: data.role,
    permissions: toStrings(data.permissions),
    allowed_namespaces: toStrings(data.allowed_namespaces),
    extra_permissions: toStrings(data.extra_permissions),
  };
};

export type PermissionMatrixRow = {
  permission: string;
  description: string;
  admin: boolean;
  developer: boolean;
  viewer: boolean;
};

export interface CustomRoleRecord {
  id: string;
  name: string;
  description: string;
  permissions: string;
  created_at: string;
  updated_at: string;
}

export const listCustomRoles = async (): Promise<CustomRoleRecord[]> => {
  const response = await api.get("/rbac/custom-roles");
  return response.data;
};

export const createCustomRole = async (data: {
  name: string;
  description?: string;
  permissions?: string;
}): Promise<CustomRoleRecord> => {
  const response = await api.post("/rbac/custom-roles", data);
  return response.data;
};

export const updateCustomRole = async (
  id: string,
  data: {
    name?: string;
    description?: string;
    permissions?: string;
  },
): Promise<CustomRoleRecord> => {
  const response = await api.put(`/rbac/custom-roles/${id}`, data);
  return response.data;
};

export const deleteCustomRole = async (id: string): Promise<void> => {
  await api.delete(`/rbac/custom-roles/${id}`);
};

export const getPermissionMatrix = async (): Promise<{
  roles: string[];
  matrix: PermissionMatrixRow[];
  valid_extra_permissions?: string[];
}> => {
  const response = await api.get("/rbac/matrix");
  return response.data;
};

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

export const createTemplate = async (data: {
  name: string;
  description?: string;
  cpu: number;
  memory: string;
  disk: string;
  image: string;
  network?: string;
  auto_start?: boolean;
  ssh_keys?: string[];
  labels?: Record<string, string>;
}): Promise<VmTemplate> => {
  const response = await api.post("/templates", data);
  return response.data;
};

export const deleteTemplate = async (id: string): Promise<void> => {
  await api.delete(`/templates/${id}`);
};

export const listVmSnapshots = async (vmId: string): Promise<import("@/types").VmSnapshotInfo[]> => {
  const response = await api.get(`/vms/${encodeURIComponent(vmId)}/snapshots`);
  return response.data;
};

export const restoreVm = async (
  vmId: string,
  snapshotName: string,
): Promise<{ status: string; restore_name: string }> => {
  const response = await api.post(`/vms/${encodeURIComponent(vmId)}/restore`, { snapshot_name: snapshotName });
  return response.data;
};

export const getClusterHealth = async (clusterId: string): Promise<import("@/types").ClusterHealth> => {
  const response = await api.get(`/clusters/${clusterId}/health`);
  return response.data;
};

export const getComplianceExport = async (): Promise<unknown> => {
  const response = await api.get("/security/compliance-export");
  return response.data;
};

export const getNotificationChannels = async (): Promise<import("@/types").NotificationChannel[]> => {
  const response = await api.get("/notifications/channels");
  return response.data;
};

export const createNotificationChannel = async (data: {
  name: string;
  channel_type: string;
  config: Record<string, unknown>;
  events?: string[];
}): Promise<import("@/types").NotificationChannel> => {
  const response = await api.post("/notifications/channels", data);
  return response.data;
};

export const deleteNotificationChannel = async (id: string): Promise<void> => {
  await api.delete(`/notifications/channels/${id}`);
};

export const testNotificationChannel = async (id: string): Promise<void> => {
  await api.post(`/notifications/channels/${id}/test`);
};

export const restoreVeleroBackup = async (data: {
  backup_name: string;
  restore_name?: string;
  namespace?: string;
}): Promise<{ restore_name: string; backup_name: string }> => {
  const response = await api.post("/backups/velero/restore", data);
  return response.data;
};

export const listVeleroRestores = async (): Promise<
  Array<{ name: string; namespace: string; phase?: string; created_at?: string }>
> => {
  const response = await api.get("/backups/velero/restores");
  return response.data;
};

export const createTemplateFromVm = async (
  vmId: string,
  data: { name: string; description?: string },
): Promise<VmTemplate> => {
  const response = await api.post(`/vms/${encodeURIComponent(vmId)}/as-template`, data);
  return response.data;
};

export const getGitopsSyncLog = async (
  repoId: string,
): Promise<Array<{ id: string; status: string; message?: string; created_at: string }>> => {
  const response = await api.get(`/gitops/repositories/${repoId}/sync-log`);
  return response.data;
};

export const getGitopsManifests = async (
  repoId: string,
): Promise<Array<{ name: string; namespace: string; api_version: string }>> => {
  const response = await api.get(`/gitops/repositories/${repoId}/manifests`);
  return response.data;
};

export const getGitopsDrift = async (
  repoId: string,
): Promise<{
  only_in_git: Array<{ name: string; namespace: string }>;
  only_in_cluster: Array<{ name: string; namespace: string }>;
  in_sync: Array<{ name: string; namespace: string }>;
}> => {
  const response = await api.get(`/gitops/repositories/${repoId}/drift`);
  return response.data;
};

export const reconcileGitopsRepository = async (
  repoId: string,
  dryRun = false,
  prune = false,
): Promise<{
  applied: number;
  skipped: number;
  errors: string[];
  manifests: Array<{ name: string; namespace: string; api_version: string }>;
}> => {
  const response = await api.post(`/gitops/repositories/${repoId}/reconcile`, null, {
    params: { dry_run: dryRun, prune },
  });
  return response.data;
};

export const getLdapSettings = async (): Promise<{
  enabled: boolean;
  url?: string;
  base_dn?: string;
  user_filter: string;
  default_role: string;
  bind_dn?: string;
  bind_password_configured: boolean;
  source: string;
}> => {
  const response = await api.get("/settings/ldap");
  return response.data;
};

export const testLdapSettings = async (): Promise<{ status: string; message: string }> => {
  const response = await api.post("/settings/ldap/test");
  return response.data;
};

export const syncVeleroSchedules = async (): Promise<void> => {
  await api.post("/backups/policies/sync-velero");
};

export const getStorageClassRecommendations = async (): Promise<
  Array<{ name: string; provisioner?: string; is_default: boolean; recommendation: string }>
> => {
  const response = await api.get("/storage/class-recommendations");
  return response.data;
};

export const dryRunNetworkPolicy = async (
  policy: Record<string, unknown>,
  namespace?: string,
): Promise<unknown> => {
  const response = await api.post(
    "/network-policies/dry-run",
    { policy },
    { params: namespace ? { namespace } : {} },
  );
  return response.data;
};

export const replaceNetworkPolicy = async (
  name: string,
  policy: Record<string, unknown>,
  namespace?: string,
): Promise<unknown> => {
  const response = await api.put(`/network-policies/${encodeURIComponent(name)}`, policy, {
    params: namespace ? { namespace } : {},
  });
  return response.data;
};

export const updateLdapSettings = async (data: {
  enabled?: boolean;
  url?: string;
  base_dn?: string;
  user_filter?: string;
  default_role?: string;
  bind_dn?: string;
  bind_password?: string;
}): Promise<unknown> => {
  const response = await api.put("/settings/ldap", data);
  return response.data;
};

export const updateBackupPolicy = async (
  id: string,
  data: Partial<{
    description: string;
    enabled: boolean;
    schedule_cron: string;
    retention_days: number;
    s3_endpoint: string;
    s3_bucket: string;
  }>,
): Promise<BackupPolicy> => {
  const response = await api.put(`/backups/policies/${id}`, data);
  return response.data;
};

export const createNetworkPolicy = async (
  body: Record<string, unknown>,
  namespace?: string,
): Promise<unknown> => {
  const response = await api.post("/network-policies", body, {
    params: namespace ? { namespace } : {},
  });
  return response.data;
};

export const getNetworkPolicy = async (
  name: string,
  namespace?: string,
): Promise<Record<string, unknown>> => {
  const response = await api.get(`/network-policies/${encodeURIComponent(name)}`, {
    params: namespace ? { namespace } : {},
  });
  return response.data;
};

export const deleteNetworkPolicy = async (
  name: string,
  namespace?: string,
): Promise<void> => {
  await api.delete(`/network-policies/${encodeURIComponent(name)}`, {
    params: namespace ? { namespace } : {},
  });
};

export const getVmiIps = async (namespace?: string) => {
  const response = await api.get("/ipam/vmi-ips", { params: namespace ? { namespace } : {} });
  return response.data;
};

export const getServiceIps = async (namespace?: string) => {
  const response = await api.get("/ipam/service-ips", { params: namespace ? { namespace } : {} });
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

// Security groups & VM exposure

export const getSecurityGroups = async (namespace?: string): Promise<SecurityGroup[]> => {
  const response = await api.get("/security-groups", { params: { namespace } });
  return response.data;
};

export const getSecurityGroup = async (id: string): Promise<SecurityGroup> => {
  const response = await api.get(`/security-groups/${encodeURIComponent(id)}`);
  return response.data;
};

export const createSecurityGroup = async (
  data: CreateSecurityGroupRequest,
): Promise<SecurityGroup> => {
  const response = await api.post("/security-groups", data);
  return response.data;
};

export const updateSecurityGroup = async (
  id: string,
  data: CreateSecurityGroupRequest,
): Promise<SecurityGroup> => {
  const response = await api.put(`/security-groups/${encodeURIComponent(id)}`, data);
  return response.data;
};

export const deleteSecurityGroup = async (id: string, force = false): Promise<void> => {
  await api.delete(`/security-groups/${encodeURIComponent(id)}`, { params: { force } });
};

export const addSecurityGroupRule = async (
  groupId: string,
  data: CreateRuleRequest,
): Promise<SecurityGroupRule> => {
  const response = await api.post(`/security-groups/${encodeURIComponent(groupId)}/rules`, data);
  return response.data;
};

export const deleteSecurityGroupRule = async (groupId: string, ruleId: string): Promise<void> => {
  await api.delete(
    `/security-groups/${encodeURIComponent(groupId)}/rules/${encodeURIComponent(ruleId)}`,
  );
};

export const getSecurityGroupCapabilities = async (
  namespace?: string,
): Promise<SecurityGroupCapabilities> => {
  const response = await api.get("/security-groups/capabilities", { params: { namespace } });
  return response.data;
};

export const getVmSecurityGroups = async (vmId: string): Promise<SecurityGroup[]> => {
  const response = await api.get(`/vms/${encodeURIComponent(vmId)}/security-groups`);
  return response.data;
};

export const attachSecurityGroupToVm = async (vmId: string, securityGroupId: string): Promise<void> => {
  await api.post(`/vms/${encodeURIComponent(vmId)}/security-groups`, {
    security_group_id: securityGroupId,
  });
};

export const detachSecurityGroupFromVm = async (vmId: string, sgId: string): Promise<void> => {
  await api.delete(
    `/vms/${encodeURIComponent(vmId)}/security-groups/${encodeURIComponent(sgId)}`,
  );
};

export const getVmExposure = async (vmId: string): Promise<VmExposureStatus | null> => {
  const response = await api.get(`/vms/${encodeURIComponent(vmId)}/exposure`);
  return response.data;
};

export const putVmExposure = async (
  vmId: string,
  spec: VmExposureSpec,
): Promise<VmExposureStatus> => {
  const response = await api.put(`/vms/${encodeURIComponent(vmId)}/exposure`, spec);
  return response.data;
};

export const deleteVmExposure = async (vmId: string): Promise<void> => {
  await api.delete(`/vms/${encodeURIComponent(vmId)}/exposure`);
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
  auth_token?: string;
}): Promise<GitopsRepository> => {
  const response = await api.post("/gitops/repositories", data);
  return response.data;
};

export const deleteGitopsRepository = async (id: string): Promise<void> => {
  await api.delete(`/gitops/repositories/${id}`);
};

export const refreshGitopsSyncStatus = async (
  id: string,
): Promise<{ repository_id: string; last_sync_status: string }> => {
  const response = await api.post(`/gitops/repositories/${id}/sync-status`);
  return response.data;
};

export const triggerBackupPolicy = async (
  id: string,
): Promise<{ backup_name: string; policy_id: string; velero_namespace: string }> => {
  const response = await api.post(`/backups/policies/${id}/trigger`);
  return response.data;
};

export const listVeleroBackups = async (): Promise<
  Array<{ name: string; namespace: string; phase?: string; created_at?: string }>
> => {
  const response = await api.get("/backups/velero");
  return response.data;
};

export interface SnapshotSchedule {
  id: string;
  vm_name: string;
  namespace: string;
  cron_expression: string;
  retention_count: number;
  last_run?: string | null;
  next_run?: string | null;
  enabled: boolean;
  cluster_id?: string | null;
  created_by?: string | null;
  created_at: string;
}

export const getSnapshotSchedules = async (): Promise<SnapshotSchedule[]> => {
  const response = await api.get("/snapshot-schedules");
  return response.data;
};

export const createSnapshotSchedule = async (data: {
  vm_name: string;
  namespace?: string;
  cron_expression: string;
  retention_count?: number;
  cluster_id?: string;
}): Promise<SnapshotSchedule> => {
  const response = await api.post("/snapshot-schedules", data);
  return response.data;
};

export const deleteSnapshotSchedule = async (id: string): Promise<void> => {
  await api.delete(`/snapshot-schedules/${id}`);
};

export interface UserRecord {
  id: string;
  username: string;
  email: string;
  role: string;
  allowed_namespaces: string;
  extra_permissions: string;
  custom_role_id?: string | null;
  created_at: string;
}

export const listUsers = async (): Promise<UserRecord[]> => {
  const response = await api.get("/users");
  return response.data;
};

export const createUser = async (data: {
  username: string;
  email: string;
  password: string;
  role: string;
  allowed_namespaces?: string;
  extra_permissions?: string;
  custom_role_id?: string;
}): Promise<UserRecord> => {
  const response = await api.post("/users", data);
  return response.data;
};

export const updateUser = async (
  id: string,
  data: {
    email?: string;
    role?: string;
    allowed_namespaces?: string;
    extra_permissions?: string;
    custom_role_id?: string;
  },
): Promise<void> => {
  await api.put(`/users/${id}`, data);
};

export const deleteUser = async (id: string): Promise<void> => {
  await api.delete(`/users/${id}`);
};

export interface ResourceQuota {
  id: string;
  scope_type: string;
  scope_value: string;
  max_vms?: number;
  max_cpu_cores?: number;
  max_memory_gb?: number;
  max_storage_gb?: number;
  max_snp_vms?: number;
  max_confidential_vcpu?: number;
  max_gpu_confidential_pods?: number;
  created_at: string;
}

export const listQuotas = async (): Promise<ResourceQuota[]> => {
  const response = await api.get("/quotas");
  return response.data;
};

export const createQuota = async (data: {
  scope_type: "namespace" | "user";
  scope_value: string;
  max_vms?: number;
  max_cpu_cores?: number;
  max_memory_gb?: number;
  max_storage_gb?: number;
  max_snp_vms?: number;
  max_confidential_vcpu?: number;
  max_gpu_confidential_pods?: number;
}): Promise<ResourceQuota> => {
  const response = await api.post("/quotas", data);
  return response.data;
};

export const deleteQuota = async (id: string): Promise<void> => {
  await api.delete(`/quotas/${id}`);
};

export const exchangeOidcCode = async (
  code: string,
): Promise<{ token: string; refresh_token: string; user: unknown }> => {
  const response = await api.post("/auth/oidc/token", { code });
  return response.data;
};

export const getOidcDiscovery = async (): Promise<import("@/types").OidcDiscoveryResult> => {
  const response = await api.get("/auth/oidc/discovery");
  return response.data;
};

// Intelligence engine
export const askCopilot = async (body: {
  question: string;
  vm_id?: string;
  incident_id?: string;
}): Promise<CopilotResponse> => {
  const response = await api.post("/intelligence/copilot/ask", body);
  return response.data;
};

export const getClusterIntelligenceForecast =
  async (): Promise<ClusterIntelligenceForecast> => {
    const response = await api.get("/intelligence/forecast/cluster");
    return response.data;
  };

export const getMigrationRisk = async (
  vmId: string,
  targetNode?: string,
): Promise<MigrationRiskAssessment> => {
  const response = await api.get(`/intelligence/migrations/${encodeURIComponent(vmId)}/risk`, {
    params: targetNode ? { target_node: targetNode } : undefined,
  });
  return response.data;
};

export const getVmIntelligenceRecommendations = async (
  vmId: string,
): Promise<ExplainableRecommendation[]> => {
  const response = await api.get(
    `/intelligence/recommendations/${encodeURIComponent(vmId)}`,
  );
  return response.data;
};

export const getIncidentGraph = async (incidentId: string): Promise<IncidentGraph> => {
  const response = await api.get(`/intelligence/incidents/${encodeURIComponent(incidentId)}/graph`);
  return response.data;
};

export const getIntelligenceAnomalies = async (
  vmNames?: string,
): Promise<ExplainableRecommendation[]> => {
  const response = await api.get("/intelligence/anomalies", {
    params: vmNames ? { vm_names: vmNames } : undefined,
  });
  return response.data;
};

export const getFederationSummary = async (): Promise<FederationSummary> => {
  const response = await api.get("/intelligence/federation/summary");
  return response.data;
};

export const getCapacityMarketplace = async (): Promise<import("@/types").CapacityMarketplace> => {
  const response = await api.get("/intelligence/capacity/marketplace");
  return response.data;
};

export const getSelfTuningStatus = async (): Promise<import("@/types").SelfTuningStatus> => {
  const response = await api.get("/intelligence/self-tuning/status");
  return response.data;
};

type PlatformEnvelope<T> = { success: boolean; data: T };

function unwrapPlatform<T>(raw: PlatformEnvelope<T>): T {
  return raw.data;
}

export const getPhaseCatalog = async (): Promise<import("@/types").PhaseCatalog> => {
  const response = await api.get<PlatformEnvelope<import("@/types").PhaseCatalog>>("/platform/phases");
  return unwrapPlatform(response.data);
};

export const getComplianceReport = async (): Promise<import("@/types").ComplianceReport> => {
  const response = await api.get<PlatformEnvelope<import("@/types").ComplianceReport>>(
    "/platform/compliance/report",
  );
  return unwrapPlatform(response.data);
};

export const getDrAutomationStatus = async (): Promise<import("@/types").DrAutomationStatus> => {
  const response = await api.get<PlatformEnvelope<import("@/types").DrAutomationStatus>>(
    "/backups/dr/status",
  );
  return unwrapPlatform(response.data);
};

export const getTemplateMarketplace = async (): Promise<import("@/types").TemplateMarketplace> => {
  const response = await api.get<PlatformEnvelope<import("@/types").TemplateMarketplace>>(
    "/platform/templates/marketplace",
  );
  return unwrapPlatform(response.data);
};

export const getPluginMarketplace = async (): Promise<import("@/types").PluginMarketplace> => {
  const response = await api.get<PlatformEnvelope<import("@/types").PluginMarketplace>>(
    "/platform/plugins/marketplace",
  );
  return unwrapPlatform(response.data);
};

export const getAwsInventory = async (): Promise<import("@/types").CloudConnectorInventory> => {
  const response = await api.get<PlatformEnvelope<import("@/types").CloudConnectorInventory>>(
    "/platform/multicloud/aws/inventory",
  );
  return unwrapPlatform(response.data);
};

export const getAzureInventory = async (): Promise<import("@/types").CloudConnectorInventory> => {
  const response = await api.get<PlatformEnvelope<import("@/types").CloudConnectorInventory>>(
    "/platform/multicloud/azure/inventory",
  );
  return unwrapPlatform(response.data);
};

export const getGcpInventory = async (): Promise<import("@/types").CloudConnectorInventory> => {
  const response = await api.get<PlatformEnvelope<import("@/types").CloudConnectorInventory>>(
    "/platform/multicloud/gcp/inventory",
  );
  return unwrapPlatform(response.data);
};

export const getMulticloudControlPlane = async (): Promise<import("@/types").MulticloudControlPlane> => {
  const response = await api.get<PlatformEnvelope<import("@/types").MulticloudControlPlane>>(
    "/platform/multicloud/control-plane",
  );
  return unwrapPlatform(response.data);
};

export const getMigrationPlan = async (
  source = "aws",
  target = "kubevirt",
): Promise<import("@/types").MigrationPlan> => {
  const response = await api.get<PlatformEnvelope<import("@/types").MigrationPlan>>(
    "/platform/multicloud/migration/plan",
    { params: { source, target } },
  );
  return unwrapPlatform(response.data);
};

export const getMirroringManifest = async (
  namespace = "traffic-mirror",
): Promise<import("@/types").MirroringManifest> => {
  const response = await api.get<PlatformEnvelope<import("@/types").MirroringManifest>>(
    "/platform/network/mirroring-manifest",
    { params: { namespace } },
  );
  return unwrapPlatform(response.data);
};

export const getLoadBalancerPools = async (): Promise<import("@/types").LoadBalancerPoolAdvice> => {
  const response = await api.get<PlatformEnvelope<import("@/types").LoadBalancerPoolAdvice>>(
    "/platform/network/load-balancer-pools",
  );
  return unwrapPlatform(response.data);
};

export const getLatencyMap = async (): Promise<import("@/types").LatencyMap> => {
  const response = await api.get<PlatformEnvelope<import("@/types").LatencyMap>>(
    "/platform/network/latency-map",
  );
  return unwrapPlatform(response.data);
};

export const getCommunityTemplates = async (): Promise<import("@/types").CommunityTemplateRow[]> => {
  const response = await api.get<PlatformEnvelope<import("@/types").CommunityTemplateRow[]>>(
    "/platform/templates/community",
  );
  return unwrapPlatform(response.data);
};

export const publishCommunityTemplate = async (body: {
  name: string;
  description?: string;
  spec: Record<string, unknown>;
  confidential?: boolean;
}): Promise<import("@/types").CommunityTemplateRow> => {
  const response = await api.post<PlatformEnvelope<import("@/types").CommunityTemplateRow>>(
    "/platform/templates/community",
    body,
  );
  return unwrapPlatform(response.data);
};

export const getPluginRatingsAll = async (): Promise<import("@/types").PluginRatingSummary[]> => {
  const response = await api.get<PlatformEnvelope<import("@/types").PluginRatingSummary[]>>(
    "/platform/plugins/ratings",
  );
  return unwrapPlatform(response.data);
};

export const ratePlugin = async (
  pluginId: string,
  body: { rating: number; review?: string },
): Promise<import("@/types").PluginRatingSummary> => {
  const response = await api.post<PlatformEnvelope<import("@/types").PluginRatingSummary>>(
    `/platform/plugins/${encodeURIComponent(pluginId)}/ratings`,
    body,
  );
  return unwrapPlatform(response.data);
};

export const getAdvancedEcosystemSnapshot = async (): Promise<
  import("@/types").AdvancedEcosystemSnapshot
> => {
  const response = await api.get<PlatformEnvelope<import("@/types").AdvancedEcosystemSnapshot>>(
    "/platform/ecosystem/advanced",
  );
  return unwrapPlatform(response.data);
};

export const getHipaaPack = async (): Promise<import("@/types").HipaaPack> => {
  const response = await api.get<PlatformEnvelope<import("@/types").HipaaPack>>(
    "/platform/compliance/hipaa",
  );
  return unwrapPlatform(response.data);
};

export const getPlatformHealthComposite = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/health/composite",
  );
  return unwrapPlatform(response.data);
};

export const createCapacityReservation = async (body: {
  namespace: string;
  cpuCores?: number;
  memoryGi?: number;
  ttlHours?: number;
}): Promise<import("@/types").CapacityReservationRow> => {
  const response = await api.post<PlatformEnvelope<import("@/types").CapacityReservationRow>>(
    "/platform/capacity/reservations",
    body,
  );
  return unwrapPlatform(response.data);
};

export const getLstmForecast = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/intelligence/forecast/lstm",
  );
  return unwrapPlatform(response.data);
};

export const getFleetEcosystemSnapshot = async (): Promise<
  import("@/types").FleetEcosystemSnapshot
> => {
  const response = await api.get<PlatformEnvelope<import("@/types").FleetEcosystemSnapshot>>(
    "/platform/ecosystem/fleet",
  );
  return unwrapPlatform(response.data);
};

export const getFeatureFlags = async (): Promise<import("@/types").FeatureFlagRow[]> => {
  const response = await api.get<PlatformEnvelope<import("@/types").FeatureFlagRow[]>>(
    "/platform/features/flags",
  );
  return unwrapPlatform(response.data);
};

export const upsertFeatureFlag = async (body: {
  key: string;
  enabled: boolean;
  description?: string;
}): Promise<import("@/types").FeatureFlagRow> => {
  const response = await api.post<PlatformEnvelope<import("@/types").FeatureFlagRow>>(
    "/platform/features/flags",
    body,
  );
  return unwrapPlatform(response.data);
};

export const createBudgetAlert = async (body: {
  scope: string;
  thresholdUsd: number;
}): Promise<import("@/types").BudgetAlertRow> => {
  const response = await api.post<PlatformEnvelope<import("@/types").BudgetAlertRow>>(
    "/platform/finops/budget-alerts",
    { scope: body.scope, threshold_usd: body.thresholdUsd },
  );
  return unwrapPlatform(response.data);
};

export const logPromptAudit = async (body: {
  prompt: string;
  model?: string;
}): Promise<Record<string, unknown>> => {
  const response = await api.post<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/ai/prompt-audit",
    body,
  );
  return unwrapPlatform(response.data);
};

export const getChaosAdvisor = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/chaos/advisor",
  );
  return unwrapPlatform(response.data);
};

export const getHorizonEcosystemSnapshot = async (): Promise<
  import("@/types").HorizonEcosystemSnapshot
> => {
  const response = await api.get<PlatformEnvelope<import("@/types").HorizonEcosystemSnapshot>>(
    "/platform/ecosystem/horizon",
  );
  return unwrapPlatform(response.data);
};

export const getEuAiActPack = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/compliance/eu-ai-act",
  );
  return unwrapPlatform(response.data);
};

export const requestComplianceExport = async (
  framework: string,
): Promise<import("@/types").ComplianceExportRow> => {
  const response = await api.post<PlatformEnvelope<import("@/types").ComplianceExportRow>>(
    "/platform/compliance/exports",
    { framework },
  );
  return unwrapPlatform(response.data);
};

export const recordMeterEvent = async (body: {
  tenantId: string;
  metric: string;
  quantity: number;
}): Promise<Record<string, unknown>> => {
  const response = await api.post<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/finops/metering",
    { tenant_id: body.tenantId, metric: body.metric, quantity: body.quantity },
  );
  return unwrapPlatform(response.data);
};

export const getRtoTracker = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/recovery/rto-tracker",
  );
  return unwrapPlatform(response.data);
};

export const getV3Snapshot = async (): Promise<import("@/types").V3Snapshot> => {
  const response = await api.get<PlatformEnvelope<import("@/types").V3Snapshot>>(
    "/platform/ecosystem/v3",
  );
  return unwrapPlatform(response.data);
};

export const getV3Phases = async (
  from = 191,
  to = 390,
): Promise<{ from: number; to: number; count: number; phases: import("@/types").V3PhasePayload[] }> => {
  const response = await api.get<
    PlatformEnvelope<{ from: number; to: number; count: number; phases: import("@/types").V3PhasePayload[] }>
  >("/platform/v3/phases", { params: { from, to } });
  return unwrapPlatform(response.data);
};

export const getV3Phase = async (id: number): Promise<import("@/types").V3PhasePayload> => {
  const response = await api.get<PlatformEnvelope<import("@/types").V3PhasePayload>>(
    `/platform/v3/phases/${id}`,
  );
  return unwrapPlatform(response.data);
};

export const activateV3Phase = async (
  id: number,
  note?: string,
): Promise<Record<string, unknown>> => {
  const response = await api.post<PlatformEnvelope<Record<string, unknown>>>(
    `/platform/v3/phases/${id}/activate`,
    { note },
  );
  return unwrapPlatform(response.data);
};

export const getV4Snapshot = async (): Promise<import("@/types").V3Snapshot> => {
  const response = await api.get<PlatformEnvelope<import("@/types").V3Snapshot>>(
    "/platform/ecosystem/v4",
  );
  return unwrapPlatform(response.data);
};

export const getV4Phases = async (
  from = 391,
  to = 690,
): Promise<{ from: number; to: number; count: number; phases: import("@/types").V3PhasePayload[] }> => {
  const response = await api.get<
    PlatformEnvelope<{ from: number; to: number; count: number; phases: import("@/types").V3PhasePayload[] }>
  >("/platform/v4/phases", { params: { from, to } });
  return unwrapPlatform(response.data);
};

export const getV4Phase = async (id: number): Promise<import("@/types").V3PhasePayload> => {
  const response = await api.get<PlatformEnvelope<import("@/types").V3PhasePayload>>(
    `/platform/v4/phases/${id}`,
  );
  return unwrapPlatform(response.data);
};

export const activateV4Phase = async (
  id: number,
  note?: string,
): Promise<Record<string, unknown>> => {
  const response = await api.post<PlatformEnvelope<Record<string, unknown>>>(
    `/platform/v4/phases/${id}/activate`,
    { note },
  );
  return unwrapPlatform(response.data);
};

export const getEnergyGridSnapshot = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v4/energy-grid/snapshot",
  );
  return unwrapPlatform(response.data);
};

export const getEnergyGridSites = async (): Promise<
  Array<{ id: string; name: string; region: string; capacityMw: number; renewablePct: number }>
> => {
  const response = await api.get<
    PlatformEnvelope<
      Array<{ id: string; name: string; region: string; capacityMw: number; renewablePct: number }>
    >
  >("/platform/v4/energy-grid/sites");
  return unwrapPlatform(response.data);
};

export const getEnergyGridReadiness = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v4/energy-grid/readiness",
  );
  return unwrapPlatform(response.data);
};

export const recordEnergyGridReading = async (body: {
  siteId: string;
  loadMw: number;
  carbonGPerKwh: number;
}): Promise<Record<string, unknown>> => {
  const response = await api.post<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v4/energy-grid/readings",
    body,
  );
  return unwrapPlatform(response.data);
};

export const getV5Snapshot = async (): Promise<import("@/types").V3Snapshot> => {
  const response = await api.get<PlatformEnvelope<import("@/types").V3Snapshot>>(
    "/platform/ecosystem/v5",
  );
  return unwrapPlatform(response.data);
};

export const getV5Phases = async (
  from = 691,
  to = 740,
): Promise<{ from: number; to: number; count: number; phases: import("@/types").V3PhasePayload[] }> => {
  const response = await api.get<
    PlatformEnvelope<{ from: number; to: number; count: number; phases: import("@/types").V3PhasePayload[] }>
  >("/platform/v5/phases", { params: { from, to } });
  return unwrapPlatform(response.data);
};

export const getV5Phase = async (id: number): Promise<import("@/types").V3PhasePayload> => {
  const response = await api.get<PlatformEnvelope<import("@/types").V3PhasePayload>>(
    `/platform/v5/phases/${id}`,
  );
  return unwrapPlatform(response.data);
};

export const activateV5Phase = async (
  id: number,
  note?: string,
): Promise<Record<string, unknown>> => {
  const response = await api.post<PlatformEnvelope<Record<string, unknown>>>(
    `/platform/v5/phases/${id}/activate`,
    { note },
  );
  return unwrapPlatform(response.data);
};

export const getAgenticSnapshot = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v5/agentic/snapshot",
  );
  return unwrapPlatform(response.data);
};

export const getAgenticTools = async (): Promise<
  Array<{ id: string; name: string; category: string; endpoint: string; description: string; enabled: boolean }>
> => {
  const response = await api.get<
    PlatformEnvelope<
      Array<{ id: string; name: string; category: string; endpoint: string; description: string; enabled: boolean }>
    >
  >("/platform/v5/agentic/tools");
  return unwrapPlatform(response.data);
};

export const getAgenticReadiness = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v5/agentic/readiness",
  );
  return unwrapPlatform(response.data);
};

export const getAgenticRuns = async (): Promise<Record<string, unknown>[]> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>[]>>(
    "/platform/v5/agentic/runs",
  );
  return unwrapPlatform(response.data);
};

export const runAgenticTool = async (body: {
  toolId: string;
  input?: Record<string, unknown>;
}): Promise<Record<string, unknown>> => {
  const response = await api.post<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v5/agentic/runs",
    body,
  );
  return unwrapPlatform(response.data);
};

export const getFinanceTradingSnapshot = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v4/finance-trading/snapshot",
  );
  return unwrapPlatform(response.data);
};

export const getFinanceTradingDesks = async (): Promise<
  Array<{ id: string; name: string; region: string; assetClass: string; latencyBudgetUs: number }>
> => {
  const response = await api.get<
    PlatformEnvelope<
      Array<{ id: string; name: string; region: string; assetClass: string; latencyBudgetUs: number }>
    >
  >("/platform/v4/finance-trading/desks");
  return unwrapPlatform(response.data);
};

export const getFinanceTradingReadiness = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v4/finance-trading/readiness",
  );
  return unwrapPlatform(response.data);
};

export const recordFinanceTradingTick = async (body: {
  deskId: string;
  symbol: string;
  price: number;
  volume: number;
}): Promise<Record<string, unknown>> => {
  const response = await api.post<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v4/finance-trading/ticks",
    body,
  );
  return unwrapPlatform(response.data);
};

export const getApiUnificationSnapshot = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v5/api-unification/snapshot",
  );
  return unwrapPlatform(response.data);
};

export const getApiUnificationSchema = async (): Promise<{ schema: string }> => {
  const response = await api.get<PlatformEnvelope<{ schema: string }>>(
    "/platform/v5/api-unification/schema",
  );
  return unwrapPlatform(response.data);
};

export const getApiUnificationGrpc = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v5/api-unification/grpc",
  );
  return unwrapPlatform(response.data);
};

export const executeGraphQlQuery = async (body: {
  query: string;
  variables?: Record<string, unknown>;
}): Promise<Record<string, unknown>> => {
  const response = await api.post<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v5/api-unification/graphql",
    body,
  );
  return unwrapPlatform(response.data);
};

export const getAutonomousOpsSnapshot = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v5/autonomous-ops/snapshot",
  );
  return unwrapPlatform(response.data);
};

export const getAutonomousOpsExecutions = async (): Promise<Record<string, unknown>[]> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>[]>>(
    "/platform/v5/autonomous-ops/executions",
  );
  return unwrapPlatform(response.data);
};

export const executeAutonomousRemediation = async (body: {
  vmId: string;
  action: string;
  namespace?: string;
}): Promise<Record<string, unknown>> => {
  const response = await api.post<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v5/autonomous-ops/execute",
    body,
  );
  return unwrapPlatform(response.data);
};

export const getPlatformMetaSnapshot = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v5/platform-meta/snapshot",
  );
  return unwrapPlatform(response.data);
};

export const getPlatformMetaVotes = async (phaseId?: number): Promise<Record<string, unknown>[]> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>[]>>(
    "/platform/v5/platform-meta/votes",
    { params: phaseId ? { phaseId } : undefined },
  );
  return unwrapPlatform(response.data);
};

export const castPlatformMetaVote = async (body: {
  phaseId: number;
  vote: number;
}): Promise<Record<string, unknown>> => {
  const response = await api.post<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v5/platform-meta/votes",
    body,
  );
  return unwrapPlatform(response.data);
};

export const getPlatformMetaChangelog = async (): Promise<Record<string, unknown>[]> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>[]>>(
    "/platform/v5/platform-meta/changelog",
  );
  return unwrapPlatform(response.data);
};

export const getV6Snapshot = async (): Promise<import("@/types").V3Snapshot> => {
  const response = await api.get<PlatformEnvelope<import("@/types").V3Snapshot>>(
    "/platform/ecosystem/v6",
  );
  return unwrapPlatform(response.data);
};

export const getV6Phases = async (
  from = 741,
  to = 790,
): Promise<{ from: number; to: number; count: number; phases: import("@/types").V3PhasePayload[] }> => {
  const response = await api.get<
    PlatformEnvelope<{ from: number; to: number; count: number; phases: import("@/types").V3PhasePayload[] }>
  >("/platform/v6/phases", { params: { from, to } });
  return unwrapPlatform(response.data);
};

export const getV6Phase = async (id: number): Promise<import("@/types").V3PhasePayload> => {
  const response = await api.get<PlatformEnvelope<import("@/types").V3PhasePayload>>(
    `/platform/v6/phases/${id}`,
  );
  return unwrapPlatform(response.data);
};

export const activateV6Phase = async (
  id: number,
  note?: string,
): Promise<Record<string, unknown>> => {
  const response = await api.post<PlatformEnvelope<Record<string, unknown>>>(
    `/platform/v6/phases/${id}/activate`,
    { note },
  );
  return unwrapPlatform(response.data);
};

export const getV7Snapshot = async (): Promise<import("@/types").V3Snapshot> => {
  const response = await api.get<PlatformEnvelope<import("@/types").V3Snapshot>>(
    "/platform/ecosystem/v7",
  );
  return unwrapPlatform(response.data);
};

export const getV7Phases = async (
  from = 791,
  to = 840,
): Promise<{ from: number; to: number; count: number; phases: import("@/types").V3PhasePayload[] }> => {
  const response = await api.get<
    PlatformEnvelope<{ from: number; to: number; count: number; phases: import("@/types").V3PhasePayload[] }>
  >("/platform/v7/phases", { params: { from, to } });
  return unwrapPlatform(response.data);
};

export const activateV7Phase = async (
  id: number,
  note?: string,
): Promise<Record<string, unknown>> => {
  const response = await api.post<PlatformEnvelope<Record<string, unknown>>>(
    `/platform/v7/phases/${id}/activate`,
    { note },
  );
  return unwrapPlatform(response.data);
};

export const getV8Snapshot = async (): Promise<import("@/types").V3Snapshot> => {
  const response = await api.get<PlatformEnvelope<import("@/types").V3Snapshot>>(
    "/platform/ecosystem/v8",
  );
  return unwrapPlatform(response.data);
};

export const getEdgeAiSnapshot = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v8/edge-ai/snapshot",
  );
  return unwrapPlatform(response.data);
};

export const getEdgeAiSites = async (): Promise<
  { id: string; name: string; region: string; tier: string; gpuSlots: number; createdAt: string }[]
> => {
  const response = await api.get<
    PlatformEnvelope<
      { id: string; name: string; region: string; tier: string; gpuSlots: number; createdAt: string }[]
    >
  >("/platform/v8/edge-ai/sites");
  return unwrapPlatform(response.data);
};

export const createEdgeAiJob = async (body: {
  siteId: string;
  modelId?: string;
  inputRef?: string;
}): Promise<{
  id: string;
  siteId: string;
  modelId?: string;
  status: string;
  inputRef: string;
  recordedAt: string;
}> => {
  const response = await api.post<
    PlatformEnvelope<{
      id: string;
      siteId: string;
      modelId?: string;
      status: string;
      inputRef: string;
      recordedAt: string;
    }>
  >("/platform/v8/edge-ai/jobs", body);
  return unwrapPlatform(response.data);
};

export const getV8Phases = async (
  from = 841,
  to = 890,
): Promise<{ from: number; to: number; count: number; phases: import("@/types").V3PhasePayload[] }> => {
  const response = await api.get<
    PlatformEnvelope<{ from: number; to: number; count: number; phases: import("@/types").V3PhasePayload[] }>
  >("/platform/v8/phases", { params: { from, to } });
  return unwrapPlatform(response.data);
};

export const activateV8Phase = async (
  id: number,
  note?: string,
): Promise<Record<string, unknown>> => {
  const response = await api.post<PlatformEnvelope<Record<string, unknown>>>(
    `/platform/v8/phases/${id}/activate`,
    { note },
  );
  return unwrapPlatform(response.data);
};

export const getHyperscaleV7Snapshot = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v7/hyperscale/snapshot",
  );
  return unwrapPlatform(response.data);
};

export const getHyperscaleV7Clusters = async (): Promise<Record<string, unknown>[]> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>[]>>(
    "/platform/v7/hyperscale/clusters",
  );
  return unwrapPlatform(response.data);
};

export const getQuantumEdgeV6Snapshot = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v6/quantum-edge/snapshot",
  );
  return unwrapPlatform(response.data);
};

export const getQuantumEdgeV6Nodes = async (): Promise<Record<string, unknown>[]> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>[]>>(
    "/platform/v6/quantum-edge/nodes",
  );
  return unwrapPlatform(response.data);
};

export const getBiotechSnapshot = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v4/biotech/snapshot",
  );
  return unwrapPlatform(response.data);
};

export const getBiotechLabs = async (): Promise<Record<string, unknown>[]> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>[]>>(
    "/platform/v4/biotech/labs",
  );
  return unwrapPlatform(response.data);
};

export const getClimateSnapshot = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v4/climate/snapshot",
  );
  return unwrapPlatform(response.data);
};

export const getTelco5gSnapshot = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v4/telco-5g/snapshot",
  );
  return unwrapPlatform(response.data);
};

export const getWaterUtilitySnapshot = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v4/water-utility/snapshot",
  );
  return unwrapPlatform(response.data);
};

export const getSovereignV3Snapshot = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v5/sovereign-v3/snapshot",
  );
  return unwrapPlatform(response.data);
};

export const getSovereignV3Peers = async (): Promise<Record<string, unknown>[]> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>[]>>(
    "/platform/v5/sovereign-v3/peers",
  );
  return unwrapPlatform(response.data);
};

export const registerSovereignV3Peer = async (body: {
  name: string;
  region: string;
  trustDomain: string;
}): Promise<Record<string, unknown>> => {
  const response = await api.post<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v5/sovereign-v3/peers",
    body,
  );
  return unwrapPlatform(response.data);
};

export const getSovereignV3Readiness = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v5/sovereign-v3/readiness",
  );
  return unwrapPlatform(response.data);
};

export const getDefenseTacticalSnapshot = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v4/defense-tactical/snapshot",
  );
  return unwrapPlatform(response.data);
};

export const getDefenseTacticalUnits = async (): Promise<
  Array<{ id: string; callsign: string; theater: string; classification: string; readinessPct: number }>
> => {
  const response = await api.get<
    PlatformEnvelope<
      Array<{ id: string; callsign: string; theater: string; classification: string; readinessPct: number }>
    >
  >("/platform/v4/defense-tactical/units");
  return unwrapPlatform(response.data);
};

export const getDefenseTacticalReadiness = async (): Promise<Record<string, unknown>> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v4/defense-tactical/readiness",
  );
  return unwrapPlatform(response.data);
};

export const recordDefenseTacticalMission = async (body: {
  unitId: string;
  missionCode: string;
  status?: string;
}): Promise<Record<string, unknown>> => {
  const response = await api.post<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v4/defense-tactical/missions",
    body,
  );
  return unwrapPlatform(response.data);
};

export const getAgenticMcpServers = async (): Promise<Record<string, unknown>[]> => {
  const response = await api.get<PlatformEnvelope<Record<string, unknown>[]>>(
    "/platform/v5/agentic/mcp",
  );
  return unwrapPlatform(response.data);
};

export const registerAgenticMcpServer = async (body: {
  name: string;
  endpoint: string;
  transport?: string;
  tools?: string[];
}): Promise<Record<string, unknown>> => {
  const response = await api.post<PlatformEnvelope<Record<string, unknown>>>(
    "/platform/v5/agentic/mcp",
    body,
  );
  return unwrapPlatform(response.data);
};

export const inferTransformerNlp = async (body: {
  prompt: string;
}): Promise<Record<string, unknown>> => {
  const response = await api.post<PlatformEnvelope<Record<string, unknown>>>(
    "/intelligence/nlp/transformer",
    body,
  );
  return unwrapPlatform(response.data);
};

export const getMonitoringDashboards = async (): Promise<import("@/types").MonitoringDashboardList> => {
  const response = await api.get("/observability/dashboards");
  return response.data;
};

export const simulateTwin = async (body: {
  vm_id: string;
  cpu_cores?: number;
  memory_gi?: number;
  target_node?: string;
  storage_class?: string;
}): Promise<TwinSimulationResult> => {
  const response = await api.post("/intelligence/twin/simulate", body);
  return response.data;
};

// —— Confidential computing (Ragnarok + Axiom composite) ——

type ConfidentialEnvelope<T> = { success: boolean; data: T };

function unwrapConfidential<T>(raw: ConfidentialEnvelope<T>): T {
  return raw.data;
}

export const getConfidentialCapabilities = async (): Promise<TeeCapabilities> => {
  const response = await api.get<ConfidentialEnvelope<TeeCapabilities>>(
    "/confidential/capabilities",
  );
  return unwrapConfidential(response.data);
};

export const getConfidentialTrustScoresFleet = async (): Promise<NetworkTrustScore[]> => {
  const response = await api.get<ConfidentialEnvelope<NetworkTrustScore[]>>(
    "/confidential/trust-scores",
  );
  return unwrapConfidential(response.data);
};

export const getConfidentialImages = async (): Promise<MeasuredImageManifest[]> => {
  const response = await api.get<ConfidentialEnvelope<MeasuredImageManifest[]>>(
    "/confidential/images",
  );
  return unwrapConfidential(response.data);
};

export const getSovereignStatus = async (): Promise<SovereignConfig> => {
  const response = await api.get<ConfidentialEnvelope<SovereignConfig>>(
    "/confidential/sovereign/status",
  );
  return unwrapConfidential(response.data);
};

export const getRuntimePools = async (): Promise<import("@/types").RuntimePoolEntry[]> => {
  const response = await api.get<ConfidentialEnvelope<import("@/types").RuntimePoolEntry[]>>(
    "/confidential/runtime-pools",
  );
  return unwrapConfidential(response.data);
};

export const createRuntimePool = async (
  spec: import("@/types").RuntimePoolSpec,
): Promise<void> => {
  await api.post("/confidential/runtime-pools", spec);
};

export const deleteRuntimePool = async (name: string): Promise<void> => {
  await api.delete(`/confidential/runtime-pools/${encodeURIComponent(name)}`);
};

export const getFirmwareInventory = async (): Promise<import("@/types").FirmwareInventory> => {
  const response = await api.get<ConfidentialEnvelope<import("@/types").FirmwareInventory>>(
    "/confidential/firmware-inventory",
  );
  return unwrapConfidential(response.data);
};

export const createKataWorkload = async (body: {
  name: string;
  namespace: string;
  image: string;
  runtimePoolRef: string;
  securityProfile?: string;
  command?: string[];
  gpuCount?: number;
  cpuLimit?: string;
  memoryLimit?: string;
  annotations?: Record<string, string>;
  sandboxAnnotations?: Record<string, string>;
  containers?: {
    name: string;
    image: string;
    env?: Record<string, string>;
    ports?: { containerPort: number; name?: string }[];
    command?: string[];
  }[];
}): Promise<{
  name: string;
  namespace: string;
  runtimeClass: string;
  pool: string;
  containerCount?: number;
}> => {
  const response = await api.post<
    ConfidentialEnvelope<{
      name: string;
      namespace: string;
      runtimeClass: string;
      pool: string;
      containerCount?: number;
    }>
  >("/confidential/kata/workloads", body);
  return unwrapConfidential(response.data);
};

export const getKataTemplates = async (): Promise<
  {
    id: string;
    name: string;
    description: string;
    tee: string;
    runtimePoolRef: string;
    runtimeClass: string;
    gpuCount: number;
    image: string;
    containers: { name: string; image: string; command?: string[] }[];
    annotations: Record<string, string>;
    command: string[];
  }[]
> => {
  const response = await api.get<
    ConfidentialEnvelope<
      {
        id: string;
        name: string;
        description: string;
        tee: string;
        runtimePoolRef: string;
        runtimeClass: string;
        gpuCount: number;
        image: string;
        containers: { name: string; image: string; command?: string[] }[];
        annotations: Record<string, string>;
        command: string[];
      }[]
    >
  >("/confidential/kata/templates");
  return unwrapConfidential(response.data);
};

export const validateKataInitData = async (body: {
  policy: string;
  workloadName?: string;
  hypervisorVcpus?: number;
  hypervisorMemoryMb?: number;
}): Promise<{
  valid: boolean;
  violations: string[];
  annotations: Record<string, string>;
  policyHash: string;
  initDataPreview: string;
}> => {
  const response = await api.post<
    ConfidentialEnvelope<{
      valid: boolean;
      violations: string[];
      annotations: Record<string, string>;
      policyHash: string;
      initDataPreview: string;
    }>
  >("/confidential/kata/init-data/validate", body);
  return unwrapConfidential(response.data);
};

export const generateKataInitData = async (body: {
  policy: string;
  workloadName?: string;
  hypervisorVcpus?: number;
  hypervisorMemoryMb?: number;
}): Promise<{
  valid: boolean;
  violations: string[];
  annotations: Record<string, string>;
  policyHash: string;
  initDataPreview: string;
}> => {
  const response = await api.post<
    ConfidentialEnvelope<{
      valid: boolean;
      violations: string[];
      annotations: Record<string, string>;
      policyHash: string;
      initDataPreview: string;
    }>
  >("/confidential/kata/init-data/generate", body);
  return unwrapConfidential(response.data);
};

export const getKataCatalog = async (): Promise<import("@/types").KataCatalog> => {
  const response = await api.get<ConfidentialEnvelope<import("@/types").KataCatalog>>(
    "/confidential/kata/catalog",
  );
  return unwrapConfidential(response.data);
};

export const getKataInventory = async (): Promise<import("@/types").KataInventory> => {
  const response = await api.get<ConfidentialEnvelope<import("@/types").KataInventory>>(
    "/confidential/kata/inventory",
  );
  return unwrapConfidential(response.data);
};

export const getKataPreflight = async (): Promise<import("@/types").KataPreflight> => {
  const response = await api.get<ConfidentialEnvelope<import("@/types").KataPreflight>>(
    "/confidential/kata/preflight",
  );
  return unwrapConfidential(response.data);
};

export const deleteKataWorkload = async (namespace: string, name: string): Promise<void> => {
  await api.delete(`/confidential/kata/workloads/${encodeURIComponent(namespace)}/${encodeURIComponent(name)}`);
};

// FluxVM disposable VMs — parallel workload type, not part of the
// confidential/Kata surface above (see backend/src/routes/fluxvm.rs).
export const listFluxVmVms = async (
  namespace?: string,
): Promise<import("@/types").FluxVmVm[]> => {
  const response = await api.get<ConfidentialEnvelope<import("@/types").FluxVmVm[]>>(
    "/fluxvm/vms",
    { params: namespace ? { namespace } : undefined },
  );
  return unwrapConfidential(response.data);
};

export const createFluxVmVm = async (body: {
  name: string;
  namespace: string;
  node: string;
  backend?: string;
  image: string;
  vcpus?: number;
  memoryMib?: number;
  diskSizeGib?: number;
  networkMode?: string;
  storage?: string;
  ttlSeconds?: number;
}): Promise<import("@/types").FluxVmVm> => {
  const response = await api.post<ConfidentialEnvelope<import("@/types").FluxVmVm>>(
    "/fluxvm/vms",
    body,
  );
  return unwrapConfidential(response.data);
};

export const getFluxVmVm = async (
  namespace: string,
  name: string,
): Promise<import("@/types").FluxVmVm> => {
  const response = await api.get<ConfidentialEnvelope<import("@/types").FluxVmVm>>(
    `/fluxvm/vms/${encodeURIComponent(namespace)}/${encodeURIComponent(name)}`,
  );
  return unwrapConfidential(response.data);
};

export const deleteFluxVmVm = async (namespace: string, name: string): Promise<void> => {
  await api.delete(`/fluxvm/vms/${encodeURIComponent(namespace)}/${encodeURIComponent(name)}`);
};

export const getFluxVmNodes = async (): Promise<import("@/types").FluxVmNodeInfo[]> => {
  const response = await api.get<ConfidentialEnvelope<import("@/types").FluxVmNodeInfo[]>>(
    "/fluxvm/nodes",
  );
  return unwrapConfidential(response.data);
};

/** Whether the DisposableVm CRD (sibling FluxVM repo's operator) is installed on this cluster. */
export const getFluxVmCapability = async (): Promise<{ available: boolean }> => {
  const response = await api.get<ConfidentialEnvelope<{ available: boolean }>>(
    "/fluxvm/capability",
  );
  return unwrapConfidential(response.data);
};

export const getGpuQuotaUsage = async (
  namespace?: string,
): Promise<{
  gpuPoolWorkloads: number;
  maxGpuConfidentialPods?: number;
  maxSnpVms?: number;
  maxConfidentialVcpu?: number;
  atLimit?: boolean;
  namespace?: string;
}> => {
  const response = await api.get<
    ConfidentialEnvelope<{
      gpuPoolWorkloads: number;
      maxGpuConfidentialPods?: number;
      maxSnpVms?: number;
      maxConfidentialVcpu?: number;
      atLimit?: boolean;
      namespace?: string;
    }>
  >("/confidential/gpu-quota-usage", { params: namespace ? { namespace } : undefined });
  return unwrapConfidential(response.data);
};

export const exportConfidentialAudit = async (
  format: "json" | "ndjson" = "json",
  limit = 1000,
): Promise<unknown> => {
  const response = await api.get("/governance/confidential-audit/export", {
    params: { format, limit },
  });
  return response.data;
};

export const getSecurityProfiles = async (): Promise<
  import("@/types").SecurityProfileInfo[]
> => {
  const response = await api.get<ConfidentialEnvelope<import("@/types").SecurityProfileInfo[]>>(
    "/confidential/security-profiles",
  );
  return unwrapConfidential(response.data);
};

export const getFabricReadiness = async (): Promise<import("@/types").FabricReadiness> => {
  const response = await api.get<ConfidentialEnvelope<import("@/types").FabricReadiness>>(
    "/confidential/fabric/readiness",
  );
  return unwrapConfidential(response.data);
};

export const getPlatformSummary = async (): Promise<import("@/types").PlatformSummary> => {
  const response = await api.get<ConfidentialEnvelope<import("@/types").PlatformSummary>>(
    "/confidential/platform/summary",
  );
  return unwrapConfidential(response.data);
};

export const getConfidentialHubBundle = async (): Promise<
  import("@/types").ConfidentialHubBundle
> => {
  const response = await api.get<ConfidentialEnvelope<import("@/types").ConfidentialHubBundle>>(
    "/confidential/hub/bundle",
  );
  return unwrapConfidential(response.data);
};

export const validateTrustPolicy = async (body: {
  policy?: string | Record<string, unknown>;
  vmSpec?: Record<string, unknown>;
}): Promise<import("@/types").TrustPolicyValidation> => {
  const response = await api.post<ConfidentialEnvelope<import("@/types").TrustPolicyValidation>>(
    "/confidential/trust-policy/validate",
    body,
  );
  return unwrapConfidential(response.data);
};

export const getTrustDomains = async (): Promise<import("@/types").TrustDomain[]> => {
  const response = await api.get<{ data: import("@/types").TrustDomain[] }>(
    "/governance/trust-domains",
  );
  return response.data.data;
};

export const createTrustDomain = async (body: {
  name: string;
  description?: string;
  allowedPools: string[];
  namespaceBindings: string[];
  spiffeTrustDomain?: string;
}): Promise<import("@/types").TrustDomain> => {
  const response = await api.post<{ data: import("@/types").TrustDomain }>(
    "/governance/trust-domains",
    body,
  );
  return response.data.data;
};

export const deleteTrustDomain = async (id: string): Promise<void> => {
  await api.delete(`/governance/trust-domains/${encodeURIComponent(id)}`);
};

export const getConfidentialAudit = async (
  limit = 100,
): Promise<import("@/types").ConfidentialAuditEvent[]> => {
  const response = await api.get<{ data: import("@/types").ConfidentialAuditEvent[] }>(
    "/governance/confidential-audit",
    { params: { limit } },
  );
  return response.data.data;
};

export const getSecretStatus = async (
  vmId: string,
): Promise<AttestGatedSecretStatus[]> => {
  const response = await api.get<ConfidentialEnvelope<AttestGatedSecretStatus[]>>(
    `/confidential/secrets/${encodeURIComponent(vmId)}/status`,
  );
  return unwrapConfidential(response.data);
};

export const getCompositeStatus = async (): Promise<CompositeStatus> => {
  const base = import.meta.env.VITE_API_URL || "";
  const res = await fetch(`${base}/api/v1/confidential/composite/status`);
  if (!res.ok) {
    throw new Error(`composite status failed: ${res.status}`);
  }
  const body = (await res.json()) as ConfidentialEnvelope<CompositeStatus>;
  return unwrapConfidential(body);
};

export const postConfidentialPreflight = async (body: {
  vm_id: string;
  confidential?: ConfidentialVmSpec;
  image_path?: string;
  mode?: string;
}): Promise<PreflightResult> => {
  const response = await api.post<ConfidentialEnvelope<PreflightResult>>(
    "/confidential/preflight",
    body,
  );
  return unwrapConfidential(response.data);
};

export const postTrustEvaluate = async (body: {
  vm_id: string;
  confidential?: ConfidentialVmSpec;
}): Promise<TrustEvaluateResult | TrustEnforceResult> => {
  const response = await api.post<
    ConfidentialEnvelope<TrustEvaluateResult | TrustEnforceResult>
  >("/confidential/trust/evaluate", body);
  return unwrapConfidential(response.data);
};

export const postTrustEnforce = async (body: {
  vm_id: string;
  confidential?: ConfidentialVmSpec;
}): Promise<TrustEnforceResult> => {
  const response = await api.post<ConfidentialEnvelope<TrustEnforceResult>>(
    "/confidential/trust/enforce",
    body,
  );
  return unwrapConfidential(response.data);
};

export const getIntelligenceFeaturePreview = async (
  feature: string,
): Promise<{ feature: string; status: string; message: string }> => {
  const response = await api.get(`/intelligence/features/${encodeURIComponent(feature)}`);
  return response.data;
};

export const postGuestkitInspect = async (body: {
  vm_id: string;
  image_path?: string;
  mode?: string;
}): Promise<unknown> => {
  const response = await api.post<ConfidentialEnvelope<unknown>>(
    "/confidential/guestkit/inspect",
    body,
  );
  return unwrapConfidential(response.data);
};

export const postConfidentialPlacement = async (body: {
  vm_id: string;
  candidates?: string[];
  confidential?: ConfidentialVmSpec;
}): Promise<PlacementResult> => {
  const response = await api.post("/intelligence/placement/confidential", body);
  return response.data;
};

export const getAttestationStatus = async (
  vmId: string,
): Promise<AttestationStatus> => {
  const response = await api.get<ConfidentialEnvelope<AttestationStatus>>(
    `/confidential/attestation/${encodeURIComponent(vmId)}/status`,
  );
  return unwrapConfidential(response.data);
};

export const explainAttestation = async (
  vmId: string,
): Promise<ExplainReport> => {
  const response = await api.get<ConfidentialEnvelope<ExplainReport>>(
    `/confidential/attestation/${encodeURIComponent(vmId)}/explain`,
  );
  return unwrapConfidential(response.data);
};

export const getConfidentialTrustScore = async (
  vmId: string,
): Promise<NetworkTrustScore> => {
  const response = await api.get<ConfidentialEnvelope<NetworkTrustScore>>(
    `/confidential/trust-score/${encodeURIComponent(vmId)}`,
  );
  return unwrapConfidential(response.data);
};

export const postAttestationVerify = async (body: {
  vm_id: string;
  tee: string;
  report_b64: string;
  launch_digest?: string;
}): Promise<unknown> => {
  const response = await api.post<ConfidentialEnvelope<unknown>>(
    "/confidential/attestation/verify",
    body,
  );
  return unwrapConfidential(response.data);
};

export type { ConfidentialVmSpec };

export default api;
