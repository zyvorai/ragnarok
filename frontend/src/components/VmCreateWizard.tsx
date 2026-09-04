// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect } from "react";
import { useNavigate, useSearchParams } from "react-router-dom";
import { isAxiosError } from "axios";
import {
  createSshKey,
  createVm,
  getNetworks,
  getSecurityGroups,
  getSecurityProfiles,
  getSshKeys,
  getTemplates,
  listNamespaces,
} from "@/services/api";
import { useAuthStore } from "@/stores/auth";
import ErrorAlert from "@/components/ui/ErrorAlert";
import { CARD_SURFACE_CLASS } from "@/utils/formClasses";
import { Server, Settings, Network, HardDrive, Check, KeyRound, Globe, Lock } from "lucide-react";
import Modal from "@/components/ui/Modal";
import ConfidentialVmOptions from "@/components/vm/ConfidentialVmOptions";
import ConfidentialPlacementCard from "@/components/confidential/ConfidentialPlacementCard";
import {
  CONFIDENTIAL_TEMPLATE_PRESETS,
  confidentialFromTemplateLabels,
} from "@/lib/confidentialTemplatePresets";
import type {
  ConfidentialVmSpec,
  ExposedPort,
  ExposureMode,
  Network as NetworkType,
  SecurityGroup,
  SshKey,
  VirtualMachine,
  VmTemplate,
} from "@/types";

interface VmConfig {
  name: string;
  cpu: number;
  memory: string;
  disk: string;
  image: string;
  network: string;
  namespace: string;
  autoStart: boolean;
  /** One SSH public key per line (optional); merged with template keys on create. */
  sshPublicKeys: string;
  /** Per-VM root password override (optional); must follow server rules (no `:`). */
  optionalRootPassword: string;
  /** When true, userdata is stored in a Secret (recommended). */
  cloudInitUseSecret: boolean;
  /** Advanced/opt-in raw #cloud-config YAML, merged (not substituted) server-side. */
  customUserData: string;
}

const steps = [
  { id: 1, name: "Basic Info", icon: Server },
  { id: 2, name: "Resources", icon: Settings },
  { id: 3, name: "Storage", icon: HardDrive },
  { id: 4, name: "Network", icon: Network },
  { id: 5, name: "Review", icon: Check },
];

const osImages = [
  { value: "quay.io/containerdisks/ubuntu:22.04", label: "Ubuntu 22.04 LTS" },
  { value: "quay.io/containerdisks/ubuntu:20.04", label: "Ubuntu 20.04 LTS" },
  { value: "quay.io/containerdisks/fedora:latest", label: "Fedora Latest" },
  { value: "quay.io/containerdisks/centos:stream9", label: "CentOS Stream 9" },
  { value: "quay.io/containerdisks/debian:11", label: "Debian 11" },
];

const NAME_REGEX = /^[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?$/;

function parseSshPublicKeysInput(raw: string): string[] | undefined {
  const lines = raw
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter((l) => l.length > 0);
  return lines.length > 0 ? lines : undefined;
}

export default function VmCreateWizard() {
  const navigate = useNavigate();
  const [searchParams] = useSearchParams();
  const [currentStep, setCurrentStep] = useState(1);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [errorField, setErrorField] = useState<string | null>(null);
  const [createdVm, setCreatedVm] = useState<VirtualMachine | null>(null);

  const [config, setConfig] = useState<VmConfig>({
    name: "",
    cpu: 2,
    memory: "4Gi",
    disk: "20Gi",
    image: osImages[0].value,
    network: "default",
    namespace: "ragnarok-vms",
    autoStart: true,
    sshPublicKeys: "",
    optionalRootPassword: "",
    cloudInitUseSecret: true,
    customUserData: "",
  });

  const [availableNetworks, setAvailableNetworks] = useState<NetworkType[]>([]);
  const [templates, setTemplates] = useState<VmTemplate[]>([]);
  const [templateId, setTemplateId] = useState<string>("");
  /** When true, show the SSH key field and send `ssh_keys` if any keys are pasted. */
  const [addSshKeysOption, setAddSshKeysOption] = useState(false);
  const [savedSshKeys, setSavedSshKeys] = useState<SshKey[]>([]);
  const [selectedKeyIds, setSelectedKeyIds] = useState<string[]>([]);
  const [newKeyName, setNewKeyName] = useState("");
  const [savingKey, setSavingKey] = useState(false);
  const [addCustomUserData, setAddCustomUserData] = useState(false);
  const [availableSecurityGroups, setAvailableSecurityGroups] = useState<SecurityGroup[]>([]);
  const [selectedSecurityGroupIds, setSelectedSecurityGroupIds] = useState<string[]>([]);
  const [exposureEnabled, setExposureEnabled] = useState(false);
  const [exposureMode, setExposureMode] = useState<ExposureMode>("nodeport");
  const [exposurePorts, setExposurePorts] = useState<ExposedPort[]>([
    { name: "ssh", port: 22, protocol: "TCP" },
  ]);
  const [confidential, setConfidential] = useState<ConfidentialVmSpec | undefined>();
  const [securityProfile, setSecurityProfile] = useState<string>("");
  const [runtimePoolRef, setRuntimePoolRef] = useState<string>("");
  const [profileOptions, setProfileOptions] = useState<
    { id: string; description: string }[]
  >([]);
  const allowedNamespaces = useAuthStore((s) => s.allowedNamespaces);
  const scopedNamespaces = allowedNamespaces.filter(Boolean);
  const [clusterNamespaces, setClusterNamespaces] = useState<string[]>([]);

  useEffect(() => {
    getNetworks({ per_page: 200 }).then((r) => setAvailableNetworks(r.items)).catch(() => {});
    getTemplates().then(setTemplates).catch(() => {});
    getSecurityProfiles()
      .then((p) => setProfileOptions(p.map((x) => ({ id: x.id, description: x.description }))))
      .catch(() => setProfileOptions([]));
    listNamespaces()
      .then((r) => setClusterNamespaces(r.items.map((i) => i.name)))
      .catch(() => setClusterNamespaces([]));
    getSshKeys().then(setSavedSshKeys).catch(() => setSavedSshKeys([]));
    getSecurityGroups().then(setAvailableSecurityGroups).catch(() => setAvailableSecurityGroups([]));
  }, []);

  const toggleSecurityGroupId = (id: string) => {
    setSelectedSecurityGroupIds((prev) =>
      prev.includes(id) ? prev.filter((g) => g !== id) : [...prev, id],
    );
  };

  const updateExposurePort = (index: number, updates: Partial<ExposedPort>) => {
    setExposurePorts((prev) => prev.map((p, i) => (i === index ? { ...p, ...updates } : p)));
  };

  const removeExposurePort = (index: number) => {
    setExposurePorts((prev) => (prev.length > 1 ? prev.filter((_, i) => i !== index) : prev));
  };

  const addExposurePort = () => {
    setExposurePorts((prev) => [...prev, { name: "", port: 80, protocol: "TCP" }]);
  };

  const toggleKeyId = (id: string) => {
    setSelectedKeyIds((prev) =>
      prev.includes(id) ? prev.filter((k) => k !== id) : [...prev, id],
    );
  };

  const handleSaveKeyFromTextarea = async () => {
    const firstLine = config.sshPublicKeys.split(/\r?\n/).find((l) => l.trim().length > 0);
    if (!firstLine || !newKeyName.trim()) return;
    setSavingKey(true);
    try {
      const saved = await createSshKey({ name: newKeyName.trim(), public_key: firstLine.trim() });
      setSavedSshKeys((prev) => [...prev, saved]);
      setSelectedKeyIds((prev) => [...prev, saved.id]);
      setNewKeyName("");
      // Drop the now-saved line from the textarea so it isn't sent twice (once via
      // ssh_key_ids, once via ssh_keys).
      updateConfig({
        sshPublicKeys: config.sshPublicKeys
          .split(/\r?\n/)
          .filter((l) => l.trim() !== firstLine.trim())
          .join("\n"),
      });
    } catch {
      // Non-fatal: the key stays in the textarea and is still sent as a raw ssh_keys entry.
    } finally {
      setSavingKey(false);
    }
  };

  const scopedNamespacesKey = scopedNamespaces.join(",");
  useEffect(() => {
    if (scopedNamespaces.length > 0) {
      setConfig((prev) =>
        scopedNamespaces.includes(prev.namespace)
          ? prev
          : { ...prev, namespace: scopedNamespaces[0] },
      );
    }
    // Keyed on the joined string, not the array reference, so this only re-runs when the
    // actual namespace list content changes, not on every render that recreates the array.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [scopedNamespacesKey]);

  const applyTemplate = (id: string) => {
    setTemplateId(id);
    if (!id) {
      return;
    }
    const t = templates.find((x) => x.id === id);
    if (!t) return;
    setConfig((prev) => ({
      ...prev,
      cpu: t.cpu,
      memory: t.memory,
      disk: t.disk,
      image: t.image,
      network: t.network || prev.network,
      autoStart: t.auto_start,
    }));
    const conf = confidentialFromTemplateLabels(t.labels);
    if (conf) setConfidential(conf);
  };

  useEffect(() => {
    const presetId = searchParams.get("preset");
    if (presetId) {
      const preset = CONFIDENTIAL_TEMPLATE_PRESETS.find((p) => p.id === presetId);
      if (preset) {
        setConfig((prev) => ({
          ...prev,
          cpu: preset.cpu,
          memory: preset.memory,
          disk: preset.disk,
          image: preset.image,
          network: preset.network,
        }));
        setConfidential(preset.confidential);
        if (preset.securityProfile) setSecurityProfile(preset.securityProfile);
        if (preset.runtimePoolRef) setRuntimePoolRef(preset.runtimePoolRef);
      }
    }
    const fromUrl = searchParams.get("template");
    if (fromUrl && templates.some((t) => t.id === fromUrl)) {
      applyTemplate(fromUrl);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps -- run when templates load from API
  }, [templates.length, searchParams.get("template"), searchParams.get("preset")]);

  const updateConfig = (updates: Partial<VmConfig>) => {
    setConfig((prev) => ({ ...prev, ...updates }));
  };

  const validateStep = (step: number): { field: string; message: string } | null => {
    switch (step) {
      case 1:
        if (!config.name.trim()) return { field: "name", message: "VM name is required" };
        if (!NAME_REGEX.test(config.name))
          return {
            field: "name",
            message: "Name must be lowercase alphanumeric with hyphens, 1-63 chars",
          };
        if (config.namespace && !NAME_REGEX.test(config.namespace))
          return {
            field: "namespace",
            message: "Namespace must be lowercase alphanumeric with hyphens",
          };
        if (
          scopedNamespaces.length > 0 &&
          !scopedNamespaces.includes(config.namespace)
        ) {
          return {
            field: "namespace",
            message: `Namespace must be one of: ${scopedNamespaces.join(", ")}`,
          };
        }
        return null;
      default:
        return null;
    }
  };

  const handleNext = () => {
    const validationError = validateStep(currentStep);
    if (validationError) {
      setError(validationError.message);
      setErrorField(validationError.field);
      return;
    }
    setError(null);
    setErrorField(null);
    if (currentStep < steps.length) {
      setCurrentStep(currentStep + 1);
    }
  };

  const handlePrevious = () => {
    setError(null);
    setErrorField(null);
    if (currentStep > 1) {
      setCurrentStep(currentStep - 1);
    }
  };

  const reviewSshKeys = parseSshPublicKeysInput(config.sshPublicKeys);

  const handleCreate = async () => {
    setLoading(true);
    setError(null);

    try {
      const vm = await createVm({
        name: config.name,
        namespace: config.namespace,
        cpu: config.cpu,
        memory: config.memory,
        disk: config.disk,
        image: config.image,
        network: config.network,
        auto_start: config.autoStart,
        ...(templateId ? { template_id: templateId } : {}),
        ...(addSshKeysOption && reviewSshKeys ? { ssh_keys: reviewSshKeys } : {}),
        ...(addSshKeysOption && selectedKeyIds.length ? { ssh_key_ids: selectedKeyIds } : {}),
        ...(config.optionalRootPassword.trim()
          ? { initial_root_password: config.optionalRootPassword.trim() }
          : {}),
        cloud_init_use_secret: config.cloudInitUseSecret,
        ...(addCustomUserData && config.customUserData.trim()
          ? { custom_user_data: config.customUserData.trim() }
          : {}),
        ...(confidential?.enabled ? { confidential } : {}),
        ...(securityProfile ? { security_profile: securityProfile } : {}),
        ...(runtimePoolRef ? { runtime_pool_ref: runtimePoolRef } : {}),
        ...(selectedSecurityGroupIds.length
          ? { security_groups: selectedSecurityGroupIds }
          : {}),
        ...(exposureEnabled && exposurePorts.some((p) => p.name.trim())
          ? {
              exposure: {
                mode: exposureMode,
                ports: exposurePorts.filter((p) => p.name.trim()),
              },
            }
          : {}),
      });

      // Always show the post-create "Connect" step -- not just when a password was
      // generated -- so every VM gets a clear path into VNC/Serial/SSH right away.
      setCreatedVm(vm);
    } catch (err: unknown) {
      if (isAxiosError(err)) {
        setError(
          err.response?.data?.error
          || err.response?.data?.message
          || err.message
          || "Failed to create VM",
        );
      } else if (err instanceof Error) {
        setError(err.message);
      } else {
        setError("Failed to create VM");
      }
    } finally {
      setLoading(false);
    }
  };

  return (
    <>
    <div className="max-w-4xl mx-auto">
      {/* Steps */}
      <div className="mb-8">
        <div className="flex items-center justify-between">
          {steps.map((step, index) => {
            const Icon = step.icon;
            const isActive = currentStep === step.id;
            const isCompleted = currentStep > step.id;

            return (
              <div key={step.id} className="flex items-center flex-1">
                <div className="flex flex-col items-center">
                  <div
                    className={`w-12 h-12 rounded-full flex items-center justify-center ${
                      isActive
                        ? "bg-primary-500 text-white"
                        : isCompleted
                          ? "bg-success text-white"
                          : "bg-slate-800/60 text-slate-400"
                    }`}
                  >
                    <Icon className="h-6 w-6" />
                  </div>
                  <span
                    className={`mt-2 text-sm ${
                      isActive || isCompleted ? "text-white" : "text-slate-400"
                    }`}
                  >
                    {step.name}
                  </span>
                </div>
                {index < steps.length - 1 && (
                  <div
                    className={`h-1 flex-1 mx-4 ${
                      isCompleted ? "bg-success" : "bg-slate-700/50"
                    }`}
                  />
                )}
              </div>
            );
          })}
        </div>
      </div>

      {/* Form */}
      <div className="overview-section-shell p-5 sm:p-8">
        {error && <ErrorAlert message={error} onDismiss={() => setError(null)} />}

        {/* Step 1: Basic Info */}
        {currentStep === 1 && (
          <div className="space-y-6">
            {templates.length > 0 && (
              <div>
                <label htmlFor="vm-template" className="block text-sm font-medium text-slate-300 mb-2">
                  Template (optional)
                </label>
                <select
                  id="vm-template"
                  value={templateId}
                  onChange={(e) => applyTemplate(e.target.value)}
                  className="input-field w-full"
                >
                  <option value="">Custom configuration</option>
                  {templates.map((t) => (
                    <option key={t.id} value={t.id}>
                      {t.name}
                    </option>
                  ))}
                </select>
                <p className="text-xs text-slate-500 mt-1">
                  Prefills the wizard from the library. On create,{" "}
                  <code className="text-slate-400">template_id</code> is sent so the API applies the
                  saved template (CPU, memory, disk, image, network, SSH keys, labels). To customize
                  hardware without changing the library entry, choose Custom configuration.
                </p>
              </div>
            )}

            <div>
              <label htmlFor="vm-name" className="block text-sm font-medium text-slate-300 mb-2">
                VM Name *
              </label>
              <input
                id="vm-name"
                type="text"
                value={config.name}
                onChange={(e) => updateConfig({ name: e.target.value })}
                className="input-field w-full"
                placeholder="my-vm"
                required
                aria-invalid={errorField === "name"}
              />
            </div>

            <div>
              <label htmlFor="vm-namespace" className="block text-sm font-medium text-slate-300 mb-2">
                Namespace
              </label>
              {scopedNamespaces.length === 0 && clusterNamespaces.length > 1 ? (
                <select
                  id="vm-namespace"
                  value={config.namespace}
                  onChange={(e) => updateConfig({ namespace: e.target.value })}
                  className="input-field w-full"
                  aria-invalid={errorField === "namespace"}
                >
                  {clusterNamespaces.map((ns) => (
                    <option key={ns} value={ns}>
                      {ns}
                    </option>
                  ))}
                </select>
              ) : scopedNamespaces.length > 1 ? (
                <select
                  id="vm-namespace"
                  value={config.namespace}
                  onChange={(e) => updateConfig({ namespace: e.target.value })}
                  className="input-field w-full"
                  aria-invalid={errorField === "namespace"}
                >
                  {scopedNamespaces.map((ns) => (
                    <option key={ns} value={ns}>
                      {ns}
                    </option>
                  ))}
                </select>
              ) : scopedNamespaces.length === 1 ? (
                <input
                  id="vm-namespace"
                  type="text"
                  readOnly
                  value={scopedNamespaces[0]}
                  className="input-field w-full opacity-70 cursor-not-allowed"
                />
              ) : (
                <input
                  id="vm-namespace"
                  type="text"
                  value={config.namespace}
                  onChange={(e) => updateConfig({ namespace: e.target.value })}
                  className="input-field w-full"
                  aria-invalid={errorField === "namespace"}
                />
              )}
              {scopedNamespaces.length > 0 && (
                <p className="text-xs text-slate-500 mt-1">
                  Restricted to your granted namespaces.
                </p>
              )}
            </div>

            <div>
              <label htmlFor="vm-os" className="block text-sm font-medium text-slate-300 mb-2">
                Operating System *
              </label>
              <select
                id="vm-os"
                value={config.image}
                onChange={(e) => updateConfig({ image: e.target.value })}
                className="input-field w-full"
              >
                {osImages.map((os) => (
                  <option key={os.value} value={os.value}>
                    {os.label}
                  </option>
                ))}
              </select>
              {config.image.toLowerCase().includes("windows") && (
                <p className="text-xs text-amber-500/90 mt-2">
                  Windows images may not apply Linux cloud-init the same way; use console or
                  image-specific provisioning for production.
                </p>
              )}
            </div>
          </div>
        )}

        {/* Step 2: Resources */}
        {currentStep === 2 && (
          <div className="space-y-6">
            <div>
              <label htmlFor="vm-cpu" className="block text-sm font-medium text-slate-300 mb-2">
                CPU Cores: {config.cpu}
              </label>
              <input
                id="vm-cpu"
                type="range"
                min="1"
                max="16"
                value={config.cpu}
                onChange={(e) =>
                  updateConfig({ cpu: parseInt(e.target.value) })
                }
                className="w-full"
              />
              <div className="flex justify-between text-xs text-slate-400 mt-1">
                <span>1 core</span>
                <span>16 cores</span>
              </div>
            </div>

            <div>
              <label htmlFor="vm-memory" className="block text-sm font-medium text-slate-300 mb-2">
                Memory
              </label>
              <select
                id="vm-memory"
                value={config.memory}
                onChange={(e) => updateConfig({ memory: e.target.value })}
                className="input-field w-full"
              >
                <option value="1Gi">1 GB</option>
                <option value="2Gi">2 GB</option>
                <option value="4Gi">4 GB</option>
                <option value="8Gi">8 GB</option>
                <option value="16Gi">16 GB</option>
                <option value="32Gi">32 GB</option>
                <option value="64Gi">64 GB</option>
              </select>
            </div>

            {profileOptions.length > 0 && (
              <div>
                <label
                  htmlFor="vm-security-profile"
                  className="block text-sm font-medium text-slate-300 mb-2"
                >
                  Security profile
                </label>
                <select
                  id="vm-security-profile"
                  value={securityProfile}
                  onChange={(e) => {
                    const id = e.target.value;
                    setSecurityProfile(id);
                    const preset = CONFIDENTIAL_TEMPLATE_PRESETS.find(
                      (p) =>
                        p.id.includes("snp") &&
                        (id === "sovereign-high"
                          ? p.workload === "general" && p.hypervisor === "cloud-hypervisor"
                          : id === "standard-confidential"
                            ? p.workload === "general"
                            : id === "sandbox"
                              ? p.workload === "edge"
                              : false),
                    );
                    if (preset) setConfidential(preset.confidential);
                    else if (id === "sandbox")
                      setConfidential({ enabled: false, tee: "sev-snp" });
                  }}
                  className="input-field w-full text-sm"
                >
                  <option value="">Custom confidential settings</option>
                  {profileOptions.map((p) => (
                    <option key={p.id} value={p.id}>
                      {p.id} — {p.description}
                    </option>
                  ))}
                </select>
                <p className="text-xs text-slate-500 mt-1">
                  Profiles resolve runtime pool and TEE policy server-side — you do not need to
                  pick a RuntimeClass.
                </p>
              </div>
            )}

            <ConfidentialVmOptions
              value={confidential}
              onChange={setConfidential}
              vmName={config.name}
            />
            <ConfidentialPlacementCard vmName={config.name} confidential={confidential} />
          </div>
        )}

        {/* Step 3: Storage */}
        {currentStep === 3 && (
          <div className="space-y-6">
            <div>
              <label htmlFor="vm-disk" className="block text-sm font-medium text-slate-300 mb-2">
                Disk Size
              </label>
              <select
                id="vm-disk"
                value={config.disk}
                onChange={(e) => updateConfig({ disk: e.target.value })}
                className="input-field w-full"
              >
                <option value="10Gi">10 GB</option>
                <option value="20Gi">20 GB</option>
                <option value="50Gi">50 GB</option>
                <option value="100Gi">100 GB</option>
                <option value="200Gi">200 GB</option>
                <option value="500Gi">500 GB</option>
              </select>
            </div>
          </div>
        )}

        {/* Step 4: Network */}
        {currentStep === 4 && (
          <div className="space-y-6">
            <div>
              <label htmlFor="vm-network" className="block text-sm font-medium text-slate-300 mb-2">
                Network
              </label>
              <select
                id="vm-network"
                value={config.network}
                onChange={(e) => updateConfig({ network: e.target.value })}
                className="input-field w-full"
              >
                <option value="default">Default (Pod Network)</option>
                {availableNetworks
                  .filter((n) => n.name !== "default")
                  .map((n) => (
                    <option key={n.name} value={n.name}>
                      {n.name} ({n.network_type})
                    </option>
                  ))}
              </select>
            </div>

            <div className={`${CARD_SURFACE_CLASS} space-y-3`}>
              <div className="flex items-start gap-3">
                <input
                  type="checkbox"
                  id="vm-ssh-keys-option"
                  checked={addSshKeysOption}
                  onChange={(e) => setAddSshKeysOption(e.target.checked)}
                  className="mt-1 h-4 w-4 shrink-0 rounded border-primary-600 text-primary-500 focus:ring-primary-500/40"
                />
                <div className="min-w-0 flex-1">
                  <label
                    htmlFor="vm-ssh-keys-option"
                    className="flex items-center gap-2 text-sm font-medium text-slate-200 cursor-pointer"
                  >
                    <KeyRound className="h-4 w-4 text-slate-400 shrink-0" aria-hidden />
                    Add SSH public keys (optional)
                  </label>
                  <p className="text-xs text-slate-500 mt-1">
                    Turn this on only if you want key-based login for the image default user (e.g.{" "}
                    <span className="text-slate-400">ubuntu</span>). The server still sets a root
                    password — a random one is generated and shown once after creation unless you
                    set an override below.
                    {templateId ? (
                      <>
                        {" "}
                        If your template already lists keys, those are applied separately; here you
                        can add your own.
                      </>
                    ) : null}
                  </p>
                </div>
              </div>
              {addSshKeysOption && (
                <div className="pt-1 space-y-3">
                  {savedSshKeys.length > 0 && (
                    <div>
                      <p className="text-xs font-medium text-slate-400 mb-1.5">Saved keys</p>
                      <div className="space-y-1.5">
                        {savedSshKeys.map((k) => (
                          <label
                            key={k.id}
                            htmlFor={`vm-ssh-key-${k.id}`}
                            className="flex items-center gap-2 text-sm text-slate-300 cursor-pointer"
                          >
                            <input
                              type="checkbox"
                              id={`vm-ssh-key-${k.id}`}
                              checked={selectedKeyIds.includes(k.id)}
                              onChange={() => toggleKeyId(k.id)}
                              className="h-4 w-4 shrink-0 rounded border-primary-600 text-primary-500 focus:ring-primary-500/40"
                            />
                            <span className="font-medium">{k.name}</span>
                            <span className="truncate text-xs text-slate-500 font-mono">
                              {k.public_key}
                            </span>
                          </label>
                        ))}
                      </div>
                    </div>
                  )}

                  <div>
                    <label htmlFor="vm-ssh-keys" className="text-xs font-medium text-slate-400 mb-1.5 block">
                      {savedSshKeys.length > 0 ? "Or paste additional keys" : "Paste keys"}
                    </label>
                    <textarea
                      id="vm-ssh-keys"
                      rows={4}
                      value={config.sshPublicKeys}
                      onChange={(e) => updateConfig({ sshPublicKeys: e.target.value })}
                      className="input-field w-full font-mono text-sm"
                      placeholder={"One key per line, e.g.\nssh-ed25519 AAAA... comment"}
                    />
                    {!selectedKeyIds.length && !reviewSshKeys?.length ? (
                      <p className="text-xs text-amber-500/90 mt-2">
                        No keys selected or pasted yet — you can continue; nothing will be sent
                        until you add at least one.
                      </p>
                    ) : null}
                  </div>

                  {reviewSshKeys?.[0] && (
                    <div className="flex items-center gap-2">
                      <input
                        type="text"
                        value={newKeyName}
                        onChange={(e) => setNewKeyName(e.target.value)}
                        placeholder="Name to save the first pasted key as"
                        className="input-field flex-1 text-sm"
                      />
                      <button
                        type="button"
                        onClick={handleSaveKeyFromTextarea}
                        disabled={!newKeyName.trim() || savingKey}
                        className="btn-secondary text-xs px-3 py-1.5 shrink-0 disabled:opacity-50"
                      >
                        {savingKey ? "Saving..." : "Save for reuse"}
                      </button>
                    </div>
                  )}
                </div>
              )}
            </div>

            <div className={`${CARD_SURFACE_CLASS} space-y-3`}>
              <div>
                <label
                  htmlFor="vm-root-pw"
                  className="block text-sm font-medium text-slate-200 mb-1"
                >
                  Root password override (optional)
                </label>
                <input
                  id="vm-root-pw"
                  type="password"
                  autoComplete="new-password"
                  value={config.optionalRootPassword}
                  onChange={(e) => updateConfig({ optionalRootPassword: e.target.value })}
                  className="input-field w-full text-sm"
                  placeholder="Empty = randomly generated and shown once after creation"
                />
                <p className="text-xs text-slate-500 mt-1">
                  Must not contain <code className="text-slate-400">:</code>. Sent only on create.
                </p>
              </div>
              <div className="flex items-start gap-3">
                <input
                  type="checkbox"
                  id="vm-ci-secret"
                  checked={config.cloudInitUseSecret}
                  onChange={(e) => updateConfig({ cloudInitUseSecret: e.target.checked })}
                  className="mt-1 h-4 w-4 shrink-0 rounded border-primary-600 text-primary-500 focus:ring-primary-500/40"
                />
                <label htmlFor="vm-ci-secret" className="text-sm text-slate-300 cursor-pointer">
                  Store cloud-init userdata in a Kubernetes Secret (<code className="text-slate-400">userdata</code>{" "}
                  key). Recommended so passwords are not inlined on the VirtualMachine object.
                </label>
              </div>
            </div>

            <div className={`${CARD_SURFACE_CLASS} space-y-3`}>
              <div className="flex items-start gap-3">
                <input
                  type="checkbox"
                  id="vm-custom-userdata-option"
                  checked={addCustomUserData}
                  onChange={(e) => setAddCustomUserData(e.target.checked)}
                  className="mt-1 h-4 w-4 shrink-0 rounded border-primary-600 text-primary-500 focus:ring-primary-500/40"
                />
                <label
                  htmlFor="vm-custom-userdata-option"
                  className="text-sm font-medium text-slate-200 cursor-pointer"
                >
                  Advanced: custom cloud-init (optional)
                </label>
              </div>
              {addCustomUserData && (
                <div className="pt-1">
                  <p className="text-xs text-amber-500/90 mb-2">
                    This is <strong>merged</strong> with ragnarok&apos;s required agent-install
                    configuration, not a replacement for it. Do not redefine{" "}
                    <code className="text-slate-400">chpasswd</code>,{" "}
                    <code className="text-slate-400">ssh_authorized_keys</code>,{" "}
                    <code className="text-slate-400">disable_root</code>, or{" "}
                    <code className="text-slate-400">ssh_pwauth</code> here — use the SSH keys
                    and root-password fields above instead; the server rejects the request if you
                    do.
                  </p>
                  <label htmlFor="vm-custom-userdata" className="sr-only">
                    Custom cloud-init user-data
                  </label>
                  <textarea
                    id="vm-custom-userdata"
                    rows={6}
                    value={config.customUserData}
                    onChange={(e) => updateConfig({ customUserData: e.target.value })}
                    className="input-field w-full font-mono text-sm"
                    placeholder={"#cloud-config\npackages:\n  - htop\nruncmd:\n  - echo hello"}
                  />
                </div>
              )}
            </div>

            <div className={`${CARD_SURFACE_CLASS} space-y-3`}>
              <div className="flex items-center justify-between">
                <label className="flex items-center gap-2 text-sm font-medium text-slate-200">
                  <Lock className="h-4 w-4 text-slate-400 shrink-0" aria-hidden />
                  Security groups (optional)
                </label>
                <a
                  href="/security-groups"
                  target="_blank"
                  rel="noreferrer"
                  className="text-xs text-primary-400 hover:underline"
                >
                  Manage groups
                </a>
              </div>
              {availableSecurityGroups.length === 0 ? (
                <p className="text-xs text-slate-500">
                  No security groups yet. Without one attached, this VM keeps today's default:
                  a private, unfiltered pod-network address.
                </p>
              ) : (
                <div className="space-y-1.5">
                  {availableSecurityGroups
                    .filter((g) => g.namespace === config.namespace)
                    .map((g) => (
                      <label
                        key={g.id}
                        htmlFor={`vm-sg-${g.id}`}
                        className="flex items-center gap-2 text-sm text-slate-300 cursor-pointer"
                      >
                        <input
                          type="checkbox"
                          id={`vm-sg-${g.id}`}
                          checked={selectedSecurityGroupIds.includes(g.id)}
                          onChange={() => toggleSecurityGroupId(g.id)}
                          className="h-4 w-4 shrink-0 rounded border-primary-600 text-primary-500 focus:ring-primary-500/40"
                        />
                        <span className="font-medium">{g.name}</span>
                        <span className="text-xs text-slate-500">
                          {g.rules.length} rule{g.rules.length === 1 ? "" : "s"}
                        </span>
                      </label>
                    ))}
                </div>
              )}
            </div>

            <div className={`${CARD_SURFACE_CLASS} space-y-3`}>
              <div className="flex items-start gap-3">
                <input
                  type="checkbox"
                  id="vm-exposure-option"
                  checked={exposureEnabled}
                  onChange={(e) => setExposureEnabled(e.target.checked)}
                  className="mt-1 h-4 w-4 shrink-0 rounded border-primary-600 text-primary-500 focus:ring-primary-500/40"
                />
                <div>
                  <label
                    htmlFor="vm-exposure-option"
                    className="flex items-center gap-2 text-sm font-medium text-slate-200 cursor-pointer"
                  >
                    <Globe className="h-4 w-4 text-slate-400 shrink-0" aria-hidden />
                    Expose ports to the world (optional)
                  </label>
                  <p className="text-xs text-slate-500 mt-1">
                    Creates a Kubernetes Service so the ports below are reachable from outside
                    the cluster. Pair this with a security group above to control who can
                    reach them -- without one, an exposed port is open to any source.
                  </p>
                </div>
              </div>
              {exposureEnabled && (
                <div className="space-y-2 pt-1">
                  <select
                    className="input-field text-sm"
                    value={exposureMode}
                    onChange={(e) => setExposureMode(e.target.value as ExposureMode)}
                  >
                    <option value="nodeport">NodePort (shared node IP, no extra IP needed)</option>
                    <option value="loadbalancer">LoadBalancer (dedicated floating IP via MetalLB)</option>
                  </select>
                  {exposurePorts.map((p, i) => (
                    <div key={i} className="grid grid-cols-[1fr_5rem_5rem_5rem_2rem] gap-2">
                      <input
                        className="input-field text-xs"
                        placeholder="name (e.g. ssh)"
                        value={p.name}
                        onChange={(e) => updateExposurePort(i, { name: e.target.value })}
                      />
                      <input
                        className="input-field text-xs"
                        type="number"
                        placeholder="port"
                        value={p.port}
                        onChange={(e) => updateExposurePort(i, { port: Number(e.target.value) })}
                      />
                      <input
                        className="input-field text-xs"
                        type="number"
                        placeholder="target"
                        value={p.target_port ?? ""}
                        onChange={(e) =>
                          updateExposurePort(i, {
                            target_port: e.target.value ? Number(e.target.value) : undefined,
                          })
                        }
                      />
                      <select
                        className="input-field text-xs"
                        value={p.protocol}
                        onChange={(e) => updateExposurePort(i, { protocol: e.target.value })}
                      >
                        <option value="TCP">TCP</option>
                        <option value="UDP">UDP</option>
                      </select>
                      <button
                        type="button"
                        onClick={() => removeExposurePort(i)}
                        disabled={exposurePorts.length <= 1}
                        className="text-red-400 disabled:opacity-30 disabled:cursor-not-allowed"
                        aria-label="Remove port"
                      >
                        &times;
                      </button>
                    </div>
                  ))}
                  <button
                    type="button"
                    onClick={addExposurePort}
                    className="btn-secondary text-xs px-3 py-1.5"
                  >
                    + Add port
                  </button>
                </div>
              )}
            </div>

            <div className="flex items-center">
              <input
                type="checkbox"
                id="autoStart"
                checked={config.autoStart}
                onChange={(e) => updateConfig({ autoStart: e.target.checked })}
                className="mr-2"
              />
              <label htmlFor="autoStart" className="text-sm text-slate-300">
                Start VM automatically after creation
              </label>
            </div>
          </div>
        )}

        {/* Step 5: Review */}
        {currentStep === 5 && (
          <div className="space-y-4">
            <div className="overview-section-header mb-4">
              <p className="section-label">Review</p>
              <h3 className="section-title !mt-0">Review Configuration</h3>
            </div>
            <div className={`${CARD_SURFACE_CLASS} space-y-2`}>
              {[
                [
                  "Template",
                  templateId
                    ? (templates.find((x) => x.id === templateId)?.name ?? templateId)
                    : "Custom",
                ],
                ["Name", config.name],
                ["Namespace", config.namespace],
                ["OS", osImages.find((os) => os.value === config.image)?.label],
                ["CPU", `${config.cpu} core${config.cpu !== 1 ? "s" : ""}`],
                ["Memory", config.memory],
                ["Disk", config.disk],
                ["Network", config.network],
                [
                  "SSH keys (optional)",
                  !addSshKeysOption
                    ? "Not using wizard keys"
                    : selectedKeyIds.length || reviewSshKeys?.length
                      ? [
                          selectedKeyIds.length ? `${selectedKeyIds.length} saved` : null,
                          reviewSshKeys?.length ? `${reviewSshKeys.length} pasted` : null,
                        ]
                          .filter(Boolean)
                          .join(" + ")
                      : "Option on, none selected or pasted",
                ],
                [
                  "Root password",
                  config.optionalRootPassword.trim()
                    ? "Custom override (sent on create)"
                    : "Randomly generated (shown once after creation)",
                ],
                [
                  "Cloud-init in Secret",
                  config.cloudInitUseSecret ? "Yes (recommended)" : "No (inline userData)",
                ],
                [
                  "Custom cloud-init",
                  addCustomUserData && config.customUserData.trim()
                    ? `${config.customUserData.trim().split(/\r?\n/).length} line(s)`
                    : "None",
                ],
                [
                  "Security groups",
                  selectedSecurityGroupIds.length ? `${selectedSecurityGroupIds.length} attached` : "None",
                ],
                [
                  "Exposed ports",
                  exposureEnabled && exposurePorts.some((p) => p.name.trim())
                    ? `${exposurePorts.filter((p) => p.name.trim()).length} via ${exposureMode}`
                    : "None",
                ],
                ["Auto-start", config.autoStart ? "Yes" : "No"],
              ].map(([label, value]) => (
                <div key={label as string} className="flex justify-between">
                  <span className="text-slate-400">{label as string}:</span>
                  <span className="text-white font-medium">{value as string}</span>
                </div>
              ))}
            </div>
          </div>
        )}

        {/* Navigation */}
        <div className="flex justify-between mt-8 pt-6 border-t border-primary-700/20">
          <button
            onClick={handlePrevious}
            disabled={currentStep === 1}
            className="btn-secondary disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
          >
            Previous
          </button>

          {currentStep < steps.length ? (
            <button
              onClick={handleNext}
              className="px-6 py-2 bg-primary-500 text-white rounded-lg hover:bg-primary-600 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
            >
              Next
            </button>
          ) : (
            <button
              onClick={handleCreate}
              disabled={loading}
              className="px-6 py-2 bg-success text-white rounded-lg hover:bg-green-700 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
            >
              {loading ? "Creating..." : "Create VM"}
            </button>
          )}
        </div>
      </div>
    </div>
    <Modal
      open={createdVm !== null}
      onClose={() => navigate("/vms")}
      titleId="vm-created-title"
      descriptionId="vm-created-desc"
      size="sm"
    >
      <div className="p-6 space-y-4">
        <h2 id="vm-created-title" className="text-lg font-semibold text-white">
          VM created
        </h2>
        <p id="vm-created-desc" className="text-sm text-slate-400">
          <code>{createdVm?.name}</code> is being provisioned.
        </p>

        {createdVm?.warnings && createdVm.warnings.length > 0 && (
          <div className="rounded-lg border border-amber-600/40 bg-amber-500/10 px-3 py-2 text-xs text-amber-300 space-y-1">
            <p className="font-medium">
              The VM was created, but some follow-up steps need attention:
            </p>
            <ul className="list-disc pl-4 space-y-0.5">
              {createdVm.warnings.map((w, i) => (
                <li key={i}>{w}</li>
              ))}
            </ul>
          </div>
        )}

        {createdVm?.generated_root_password && (
          <div className="space-y-2">
            <p className="text-sm text-slate-400">
              No password was provided, so a random one was generated for this VM's{" "}
              <code>root</code> account. Save it now — it will not be shown again.
            </p>
            <div className="flex items-center gap-2 rounded-lg bg-slate-900/60 border border-primary-700/30 px-3 py-2">
              <code className="flex-1 text-sm text-white font-mono break-all select-all">
                {createdVm.generated_root_password}
              </code>
              <button
                type="button"
                onClick={() => {
                  if (createdVm?.generated_root_password) {
                    void navigator.clipboard.writeText(createdVm.generated_root_password);
                  }
                }}
                className="btn-secondary text-xs px-2 py-1 shrink-0"
              >
                Copy
              </button>
            </div>
          </div>
        )}

        {createdVm && (
          <div className="space-y-2">
            <p className="text-sm text-slate-400">Connect now:</p>
            <div className="flex flex-wrap gap-2">
              {(["vnc", "serial", "ssh"] as const).map((type) => (
                <button
                  key={type}
                  type="button"
                  onClick={() =>
                    navigate(
                      `/vms/${encodeURIComponent(createdVm.namespace)}/${encodeURIComponent(createdVm.id)}?tab=console&type=${type}`,
                    )
                  }
                  className="btn-secondary text-xs px-3 py-1.5 uppercase tracking-wide"
                >
                  {type === "vnc" ? "VNC" : type === "ssh" ? "SSH" : "Serial"}
                </button>
              ))}
            </div>
            <p className="text-xs text-slate-500">
              SSH and VNC need the guest agent up first — usually within a minute or two of
              boot; if a connection fails right away, just retry from the VM's Console tab.
            </p>
          </div>
        )}

        <div className="flex justify-end pt-2">
          <button
            type="button"
            onClick={() => navigate("/vms")}
            className="px-6 py-2 bg-success text-white rounded-lg hover:bg-green-700 transition-colors"
          >
            Done
          </button>
        </div>
      </div>
    </Modal>
    </>
  );
}
