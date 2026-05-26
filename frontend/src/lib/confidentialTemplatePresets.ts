// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { ConfidentialVmSpec } from "@/types";

export type HypervisorKind = "kubevirt-qemu" | "cloud-hypervisor" | "kata-clh";
export type WorkloadProfile = "general" | "ai-inference" | "database" | "edge";

export interface ConfidentialTemplatePreset {
  id: string;
  name: string;
  description: string;
  cpu: number;
  memory: string;
  disk: string;
  image: string;
  network: string;
  hypervisor: HypervisorKind;
  tee: "sev-snp" | "tdx";
  workload: WorkloadProfile;
  labels: Record<string, string>;
  confidential: ConfidentialVmSpec;
  securityProfile?: string;
  runtimePoolRef?: string;
}

function baseConfidential(tee: "sev-snp" | "tdx"): ConfidentialVmSpec {
  return {
    apiVersion: "v1",
    enabled: true,
    tee,
    attestation: { required: true, policy: "strict" },
    isolation: { vtpm: true, encryptedState: true, debugAllowed: false },
    secrets: { releasePolicy: "attest-gated", provider: "vault" },
  };
}

export const CONFIDENTIAL_TEMPLATE_PRESETS: ConfidentialTemplatePreset[] = [
  {
    id: "conf-clh-snp-general",
    name: "Confidential · Cloud Hypervisor · SEV-SNP",
    description: "KubeVirt confidential VM tuned for CLH/Kata fabric (SEV-SNP, strict attestation).",
    cpu: 4,
    memory: "8Gi",
    disk: "40Gi",
    image: "quay.io/containerdisks/ubuntu:22.04",
    network: "default",
    hypervisor: "cloud-hypervisor",
    tee: "sev-snp",
    workload: "general",
    labels: {
      "ragnarok.zyvor.dev/template-profile": "confidential-clh-snp",
      "ragnarok.zyvor.dev/hypervisor": "cloud-hypervisor",
      "ragnarok.zyvor.dev/tee": "sev-snp",
      "ragnarok.zyvor.dev/workload": "general",
    },
    confidential: baseConfidential("sev-snp"),
  },
  {
    id: "conf-kata-clh-snp",
    name: "Confidential · Kata CLH · SEV-SNP",
    description: "Container workload profile for kata-clh-snp RuntimeClass (deploy via Aether).",
    cpu: 2,
    memory: "4Gi",
    disk: "20Gi",
    image: "quay.io/confidential-containers/busybox:latest",
    network: "default",
    hypervisor: "kata-clh",
    tee: "sev-snp",
    workload: "edge",
    labels: {
      "ragnarok.zyvor.dev/template-profile": "confidential-kata-clh",
      "ragnarok.zyvor.dev/hypervisor": "kata-clh",
      "ragnarok.zyvor.dev/runtime-class": "kata-clh-snp",
      "ragnarok.zyvor.dev/workload": "edge",
    },
    confidential: baseConfidential("sev-snp"),
  },
  {
    id: "conf-kubevirt-tdx",
    name: "Confidential · KubeVirt · Intel TDX",
    description: "TDX confidential VM for regulated workloads with vTPM and measured boot.",
    cpu: 8,
    memory: "16Gi",
    disk: "80Gi",
    image: "quay.io/containerdisks/ubuntu:22.04",
    network: "default",
    hypervisor: "kubevirt-qemu",
    tee: "tdx",
    workload: "database",
    labels: {
      "ragnarok.zyvor.dev/template-profile": "confidential-kubevirt-tdx",
      "ragnarok.zyvor.dev/hypervisor": "kubevirt-qemu",
      "ragnarok.zyvor.dev/tee": "tdx",
      "ragnarok.zyvor.dev/workload": "database",
    },
    confidential: baseConfidential("tdx"),
  },
  {
    id: "conf-clh-snp-ai",
    name: "Confidential · CLH · AI inference",
    description: "Larger SEV-SNP VM for GPU-ready confidential inference (pair with kata-clh-gpu-snp).",
    cpu: 8,
    memory: "32Gi",
    disk: "100Gi",
    image: "quay.io/containerdisks/ubuntu:22.04",
    network: "default",
    hypervisor: "cloud-hypervisor",
    tee: "sev-snp",
    workload: "ai-inference",
    labels: {
      "ragnarok.zyvor.dev/template-profile": "confidential-clh-snp",
      "ragnarok.zyvor.dev/hypervisor": "cloud-hypervisor",
      "ragnarok.zyvor.dev/tee": "sev-snp",
      "ragnarok.zyvor.dev/workload": "ai-inference",
    },
    confidential: baseConfidential("sev-snp"),
  },
  {
    id: "confidential-ai-gpu",
    name: "Confidential AI · GPU · SEV-SNP",
    description:
      "Kata CLH GPU pool for encrypted inference — requires kata-clh-gpu-snp RuntimeClass and GPU nodes.",
    cpu: 8,
    memory: "32Gi",
    disk: "100Gi",
    image: "quay.io/containerdisks/ubuntu:22.04",
    network: "default",
    hypervisor: "kata-clh",
    tee: "sev-snp",
    workload: "ai-inference",
    securityProfile: "sovereign-high",
    runtimePoolRef: "pool-ai-gpu-snp",
    labels: {
      "ragnarok.zyvor.dev/template-profile": "confidential-ai-gpu",
      "ragnarok.zyvor.dev/hypervisor": "kata-clh",
      "ragnarok.zyvor.dev/runtime-class": "kata-clh-gpu-snp",
      "ragnarok.zyvor.dev/workload": "ai",
    },
    confidential: baseConfidential("sev-snp"),
  },
];

export function presetToTemplatePayload(preset: ConfidentialTemplatePreset) {
  return {
    name: preset.name,
    description: preset.description,
    cpu: preset.cpu,
    memory: preset.memory,
    disk: preset.disk,
    image: preset.image,
    network: preset.network,
    labels: {
      ...preset.labels,
      "ragnarok.zyvor.dev/confidential-spec": JSON.stringify(preset.confidential),
    },
  };
}

export function confidentialFromTemplateLabels(
  labels: Record<string, unknown> | undefined,
): ConfidentialVmSpec | undefined {
  if (!labels) return undefined;
  const raw = labels["ragnarok.zyvor.dev/confidential-spec"];
  if (typeof raw === "string" && raw) {
    try {
      return JSON.parse(raw) as ConfidentialVmSpec;
    } catch {
      /* fall through */
    }
  }
  const profile = labels["ragnarok.zyvor.dev/template-profile"];
  if (typeof profile !== "string" || !profile.startsWith("confidential")) return undefined;
  const tee =
    labels["ragnarok.zyvor.dev/tee"] === "tdx" ? "tdx" : ("sev-snp" as const);
  return baseConfidential(tee);
}
