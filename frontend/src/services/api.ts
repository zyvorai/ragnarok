// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import axios from "axios";
import type { AuthConfig } from "@/types";
import type {
  AuditEntry,
  Inventory,
  NewRuntimePool,
  NewWorkload,
  RuntimePool,
  Template,
  Workload,
} from "@/types/kata";
import { redirectToLogin } from "@/auth/redirectToLogin";
import { performLogout } from "@/auth/session";
import { AUTH_STORAGE_KEY, useAuthStore } from "@/stores/auth";
import { useToastStore } from "@/stores/toast";
import { getApiErrorMessage } from "@/utils/apiError";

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

export interface CustomRoleRecord {
  id: string;
  name: string;
  description: string;
  permissions: string;
  created_at: string;
  updated_at: string;
}

export type PermissionMatrixRow = {
  permission: string;
  description: string;
  admin: boolean;
  developer: boolean;
  viewer: boolean;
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

export type NamespaceListItem = { name: string; status: string };

export type SecuritySettings = { require_mfa: boolean };

export const confirmMfa = async (code: string): Promise<void> => {
  await api.post("/auth/mfa/confirm", { code });
};

export const createCustomRole = async (data: {
  name: string;
  description?: string;
  permissions?: string;
}): Promise<CustomRoleRecord> => {
  const response = await api.post("/rbac/custom-roles", data);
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

export const deleteCustomRole = async (id: string): Promise<void> => {
  await api.delete(`/rbac/custom-roles/${id}`);
};

export const deleteUser = async (id: string): Promise<void> => {
  await api.delete(`/users/${id}`);
};

export const disableMfa = async (code: string): Promise<void> => {
  await api.post("/auth/mfa/disable", { code });
};

export const exchangeOidcCode = async (
  code: string,
): Promise<{ token: string; refresh_token: string; user: unknown }> => {
  const response = await api.post("/auth/oidc/token", { code });
  return response.data;
};

export const generateMfaBackupCodes = async (code: string): Promise<{ codes: string[] }> => {
  const response = await api.post("/auth/mfa/backup-codes", { code });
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

export const getMfaStatus = async (): Promise<{
  mfa_enabled: boolean;
  backup_codes_remaining?: number;
}> => {
  const response = await api.get("/auth/mfa/status");
  return response.data;
};

export const getOidcDiscovery = async (): Promise<import("@/types").OidcDiscoveryResult> => {
  const response = await api.get("/auth/oidc/discovery");
  return response.data;
};

export const getPermissionMatrix = async (): Promise<{
  roles: string[];
  matrix: PermissionMatrixRow[];
  valid_extra_permissions?: string[];
}> => {
  const response = await api.get("/rbac/matrix");
  return response.data;
};

export const getSecuritySettings = async (): Promise<SecuritySettings> => {
  const response = await api.get("/settings/security");
  return response.data;
};

export const listCustomRoles = async (): Promise<CustomRoleRecord[]> => {
  const response = await api.get("/rbac/custom-roles");
  return response.data;
};

export const listNamespaces = async (): Promise<{
  items: NamespaceListItem[];
  scoped: boolean;
  default_namespace: string;
}> => {
  const response = await api.get("/namespaces");
  return response.data;
};

export const listSessions = async (username?: string): Promise<SessionRecord[]> => {
  const response = await api.get("/auth/sessions", {
    params: username ? { username } : undefined,
  });
  return response.data;
};

export const listUsers = async (): Promise<UserRecord[]> => {
  const response = await api.get("/users");
  return response.data;
};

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

export const revokeSession = async (body: {
  session_id?: string;
  username?: string;
  revoke_all?: boolean;
}): Promise<void> => {
  await api.post("/auth/sessions/revoke", body);
};

export const setupMfa = async (): Promise<{ secret: string; otpauth_url: string }> => {
  const response = await api.post("/auth/mfa/setup");
  return response.data;
};

export const testLdapSettings = async (): Promise<{ status: string; message: string }> => {
  const response = await api.post("/settings/ldap/test");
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

export const updateSecuritySettings = async (
  body: Partial<SecuritySettings>,
): Promise<SecuritySettings> => {
  const response = await api.put("/settings/security", body);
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

export const listUserSessions = async (username: string): Promise<SessionRecord[]> => {
  const response = await api.get(`/auth/sessions/user/${encodeURIComponent(username)}`);
  return response.data;
};

export const getMyPermissions = async (): Promise<{
  role: string;
  permissions: string[];
  allowed_namespaces: string[];
}> => (await api.get("/auth/permissions")).data;

// Kata

export const getInventory = async (): Promise<Inventory> =>
  (await api.get("/kata/inventory")).data;

export const listPools = async (): Promise<RuntimePool[]> => (await api.get("/kata/pools")).data;

export const createPool = async (pool: NewRuntimePool): Promise<void> => {
  await api.post("/kata/pools", pool);
};

export const deletePool = async (name: string): Promise<void> => {
  await api.delete(`/kata/pools/${encodeURIComponent(name)}`);
};

export const listTemplates = async (): Promise<Template[]> =>
  (await api.get("/kata/templates")).data;

export const listWorkloads = async (): Promise<Workload[]> =>
  (await api.get("/kata/workloads")).data;

export const createWorkload = async (request: NewWorkload): Promise<Workload> =>
  (await api.post("/kata/workloads", request)).data;

export const deleteWorkload = async (namespace: string, name: string): Promise<void> => {
  await api.delete(
    `/kata/workloads/${encodeURIComponent(namespace)}/${encodeURIComponent(name)}`,
  );
};

export const checkDigest = async (
  launchDigest: string,
): Promise<{ result: "listed" | "not-listed" | "no-allow-list"; note: string }> =>
  (await api.post("/kata/digest-check", { launchDigest })).data;

export const getAuditLog = async (): Promise<{ entries: AuditEntry[]; total: number }> =>
  (await api.get("/audit", { params: { limit: 200 } })).data;

export default api;
