import axios from "axios";
import type {
  VirtualMachine,
  VmListResponse,
  CreateVmRequest,
  Network,
  Volume,
  VmMetrics,
  ClusterMetrics,
} from "@/types";
import { AUTH_STORAGE_KEY, useAuthStore } from "@/stores/auth";

const API_URL = import.meta.env.VITE_API_URL || "http://localhost:8080";

const api = axios.create({
  baseURL: `${API_URL}/api/v1`,
  timeout: 30000,
  headers: {
    "Content-Type": "application/json",
  },
});

// Inject auth token into every request
api.interceptors.request.use((config) => {
  const stored = localStorage.getItem(AUTH_STORAGE_KEY);
  if (stored) {
    try {
      const { state } = JSON.parse(stored);
      if (state?.token) {
        config.headers.Authorization = `Bearer ${state.token}`;
      }
    } catch {
      // ignore parse errors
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
      const stored = localStorage.getItem(AUTH_STORAGE_KEY);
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
                resolve(api(originalRequest));
              },
              reject,
            });
          });
        }

        originalRequest._retry = true;
        isRefreshing = true;

        try {
          const res = await api.post("/auth/refresh", {
            refresh_token: refreshToken,
          });
          const newToken = res.data.token;

          // Update stored token in both localStorage and Zustand store
          try {
            const current = JSON.parse(stored ?? "{}");
            if (current.state) {
              current.state.token = newToken;
              localStorage.setItem(AUTH_STORAGE_KEY, JSON.stringify(current));
            }
          } catch {
            // Storage was corrupted, clear it
            localStorage.removeItem(AUTH_STORAGE_KEY);
          }
          useAuthStore.getState().setToken(newToken);

          originalRequest.headers.Authorization = `Bearer ${newToken}`;
          processQueue(null, newToken);
          return api(originalRequest);
        } catch {
          processQueue(error, null);
          localStorage.removeItem(AUTH_STORAGE_KEY);
          if (window.location.pathname !== "/login") {
            window.location.href = "/login";
          }
        } finally {
          isRefreshing = false;
        }
      } else {
        // No refresh token available
        localStorage.removeItem(AUTH_STORAGE_KEY);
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
export const getVms = async (): Promise<VmListResponse> => {
  const response = await api.get("/vms");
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

export const stopVm = async (id: string): Promise<void> => {
  await api.post(`/vms/${id}/stop`, { force: false });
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
export const getNetworks = async (): Promise<Network[]> => {
  const response = await api.get("/networks");
  return response.data;
};

// Storage
export const getVolumes = async (): Promise<Volume[]> => {
  const response = await api.get("/storage/volumes");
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

export default api;
