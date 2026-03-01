export type VmStatus =
  | "running"
  | "stopped"
  | "paused"
  | "starting"
  | "stopping"
  | "failed"
  | "unknown";

export interface VirtualMachine {
  id: string;
  name: string;
  namespace: string;
  status: VmStatus;
  cpu: number;
  memory: string;
  disk: string;
  ip_address?: string;
  node?: string;
  image: string;
  created_at: string;
  updated_at: string;
}

export interface VmListResponse {
  vms: VirtualMachine[];
  total: number;
}

export interface CreateVmRequest {
  name: string;
  namespace?: string;
  cpu: number;
  memory: string;
  disk: string;
  image: string;
  network?: string;
  auto_start?: boolean;
}

export interface Network {
  name: string;
  namespace: string;
  network_type: string;
  cidr?: string;
  vlan_id?: number;
}

export interface Volume {
  name: string;
  namespace: string;
  size: string;
  storage_class: string;
  attached_to?: string;
}

export interface VmMetrics {
  vm_id: string;
  cpu_usage_percent: number;
  memory_usage_bytes: number;
  memory_total_bytes: number;
  disk_read_bytes: number;
  disk_write_bytes: number;
  network_rx_bytes: number;
  network_tx_bytes: number;
  timestamp: string;
  is_estimated?: boolean;
}

export interface ClusterMetrics {
  total_vms: number;
  running_vms: number;
  total_cpu_cores: number;
  total_memory_gb: number;
  cpu_usage_percent: number;
  memory_usage_percent: number;
  timestamp: string;
  is_estimated?: boolean;
}

export interface CostReport {
  total_monthly_cost: number;
  total_potential_savings: number;
  cost_per_vm: Array<[string, number]>;
  cost_trends: Array<{ date: string; cost: number; predicted_cost: number }>;
  waste_analysis: {
    idle_vms: string[];
    over_provisioned_vms: string[];
    unused_resources_cost: number;
    optimization_opportunities: string[];
  };
}

export type AnomalySeverity = "critical" | "warning" | "info";

export interface Anomaly {
  vm_name: string;
  anomaly_type: string;
  severity: AnomalySeverity;
  description: string;
  recommended_action: string;
  confidence: number;
}

export interface Recommendation {
  vm_name: string;
  current_cpu: number;
  current_memory: string;
  recommended_cpu: number;
  recommended_memory: string;
  confidence: number;
  reasoning: string;
  potential_savings: number;
}

export interface NlpResponse {
  understood_intent: string;
  parsed_request: {
    name?: string;
    cpu?: number;
    memory?: string;
    image?: string;
  };
  confidence: number;
  warnings: string[];
  suggested_command: string;
}
