// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

export interface RuntimeClassInfo {
  name: string;
  handler: string;
  nodeSelector: Record<string, string>;
  matchingReadyNodes: number;
}

export interface Inventory {
  runtimeClasses: RuntimeClassInfo[];
  readyNodes: number;
  kataLabelledNodes: number;
  notes: string[];
}

export interface NewRuntimePool {
  name: string;
  displayName: string;
  runtimeClass: string;
  tee: string;
  gpu: boolean;
  nodeSelector: Record<string, string>;
}

export interface RuntimePool extends NewRuntimePool {
  source: "builtin" | "crd";
  phase: "Ready" | "NoRuntimeClass" | "NoNodes";
  matchingReadyNodes: number;
}

export interface Template {
  id: string;
  name: string;
  runtimePoolRef: string;
  runtimeClass: string;
  tee: string;
  image: string;
  command: string[];
  gpuCount: number;
}

export interface NewWorkload {
  name: string;
  namespace: string;
  runtimePoolRef: string;
  image: string;
  command?: string[];
  gpuCount?: number;
  cpuLimit?: string;
  memoryLimit?: string;
}

export interface Workload {
  name: string;
  namespace: string;
  phase: string;
  runtimeClass: string | null;
  pool: string | null;
  node: string | null;
}

export interface AuditEntry {
  id: string;
  timestamp: string;
  username: string;
  action: string;
  resource_type: string;
  resource_id: string;
  status_code: number;
}
