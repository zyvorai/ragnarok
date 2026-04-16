import { useState, useEffect } from "react";
import { useNavigate } from "react-router-dom";
import { isAxiosError } from "axios";
import { createVm, getNetworks } from "@/services/api";
import ErrorAlert from "@/components/ui/ErrorAlert";
import { Server, Settings, Network, HardDrive, Check } from "lucide-react";
import type { Network as NetworkType } from "@/types";

interface VmConfig {
  name: string;
  cpu: number;
  memory: string;
  disk: string;
  image: string;
  network: string;
  namespace: string;
  autoStart: boolean;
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

export default function VmCreateWizard() {
  const navigate = useNavigate();
  const [currentStep, setCurrentStep] = useState(1);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const [config, setConfig] = useState<VmConfig>({
    name: "",
    cpu: 2,
    memory: "4Gi",
    disk: "20Gi",
    image: osImages[0].value,
    network: "default",
    namespace: "default",
    autoStart: true,
  });

  const [availableNetworks, setAvailableNetworks] = useState<NetworkType[]>([]);

  useEffect(() => {
    getNetworks({ per_page: 200 }).then((r) => setAvailableNetworks(r.items)).catch(() => {});
  }, []);

  const updateConfig = (updates: Partial<VmConfig>) => {
    setConfig((prev) => ({ ...prev, ...updates }));
  };

  const validateStep = (step: number): string | null => {
    switch (step) {
      case 1:
        if (!config.name.trim()) return "VM name is required";
        if (!NAME_REGEX.test(config.name))
          return "Name must be lowercase alphanumeric with hyphens, 1-63 chars";
        if (config.namespace && !NAME_REGEX.test(config.namespace))
          return "Namespace must be lowercase alphanumeric with hyphens";
        return null;
      default:
        return null;
    }
  };

  const handleNext = () => {
    const validationError = validateStep(currentStep);
    if (validationError) {
      setError(validationError);
      return;
    }
    setError(null);
    if (currentStep < steps.length) {
      setCurrentStep(currentStep + 1);
    }
  };

  const handlePrevious = () => {
    setError(null);
    if (currentStep > 1) {
      setCurrentStep(currentStep - 1);
    }
  };

  const handleCreate = async () => {
    setLoading(true);
    setError(null);

    try {
      await createVm({
        name: config.name,
        namespace: config.namespace,
        cpu: config.cpu,
        memory: config.memory,
        disk: config.disk,
        image: config.image,
        network: config.network,
        auto_start: config.autoStart,
      });

      navigate("/vms");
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
    <div className="max-w-4xl mx-auto">
      <h2 className="text-2xl font-bold text-white mb-8">
        Create Virtual Machine
      </h2>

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
                          : "bg-surface-50 text-slate-400"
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
                      isCompleted ? "bg-success" : "bg-surface-50"
                    }`}
                  />
                )}
              </div>
            );
          })}
        </div>
      </div>

      {/* Form */}
      <div className="bg-surface-100 rounded-lg p-8 border border-primary-700/20">
        {error && <ErrorAlert message={error} onDismiss={() => setError(null)} />}

        {/* Step 1: Basic Info */}
        {currentStep === 1 && (
          <div className="space-y-6">
            <div>
              <label htmlFor="vm-name" className="block text-sm font-medium text-slate-300 mb-2">
                VM Name *
              </label>
              <input
                id="vm-name"
                type="text"
                value={config.name}
                onChange={(e) => updateConfig({ name: e.target.value })}
                className="w-full px-4 py-2 bg-surface-50 border border-primary-700/20 rounded-lg text-white focus:outline-none focus:ring-2 focus:ring-primary-500/50"
                placeholder="my-vm"
                required
              />
            </div>

            <div>
              <label htmlFor="vm-namespace" className="block text-sm font-medium text-slate-300 mb-2">
                Namespace
              </label>
              <input
                id="vm-namespace"
                type="text"
                value={config.namespace}
                onChange={(e) => updateConfig({ namespace: e.target.value })}
                className="w-full px-4 py-2 bg-surface-50 border border-primary-700/20 rounded-lg text-white focus:outline-none focus:ring-2 focus:ring-primary-500/50"
              />
            </div>

            <div>
              <label htmlFor="vm-os" className="block text-sm font-medium text-slate-300 mb-2">
                Operating System *
              </label>
              <select
                id="vm-os"
                value={config.image}
                onChange={(e) => updateConfig({ image: e.target.value })}
                className="w-full px-4 py-2 bg-surface-50 border border-primary-700/20 rounded-lg text-white focus:outline-none focus:ring-2 focus:ring-primary-500/50"
              >
                {osImages.map((os) => (
                  <option key={os.value} value={os.value}>
                    {os.label}
                  </option>
                ))}
              </select>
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
                className="w-full px-4 py-2 bg-surface-50 border border-primary-700/20 rounded-lg text-white focus:outline-none focus:ring-2 focus:ring-primary-500/50"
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
                className="w-full px-4 py-2 bg-surface-50 border border-primary-700/20 rounded-lg text-white focus:outline-none focus:ring-2 focus:ring-primary-500/50"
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
                className="w-full px-4 py-2 bg-surface-50 border border-primary-700/20 rounded-lg text-white focus:outline-none focus:ring-2 focus:ring-primary-500/50"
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
            <h3 className="text-lg font-semibold text-white mb-4">
              Review Configuration
            </h3>
            <div className="space-y-2 bg-surface-50 rounded-lg p-4">
              {[
                ["Name", config.name],
                ["Namespace", config.namespace],
                ["OS", osImages.find((os) => os.value === config.image)?.label],
                ["CPU", `${config.cpu} cores`],
                ["Memory", config.memory],
                ["Disk", config.disk],
                ["Network", config.network],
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
            className="px-6 py-2 bg-surface-50 text-white rounded-lg hover:bg-surface-100 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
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
  );
}
