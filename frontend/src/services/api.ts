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

const API_URL = import.meta.env.VITE_API_URL || "http://localhost:8080";

const api = axios.create({
  baseURL: `${API_URL}/api/v1`,
  headers: {
    "Content-Type": "application/json",
  },
});

// Inject auth token into every request
api.interceptors.request.use((config) => {
  const stored = localStorage.getItem("kubevm-auth");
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

// Handle 401 responses by redirecting to login
api.interceptors.response.use(
  (response) => response,
  (error) => {
    if (error.response?.status === 401) {
      localStorage.removeItem("kubevm-auth");
      if (window.location.pathname !== "/login") {
        window.location.href = "/login";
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
