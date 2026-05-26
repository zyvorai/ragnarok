// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect, useCallback } from "react";
import { Copy, Check, ChevronDown, ChevronRight } from "lucide-react";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import ErrorAlert from "@/components/ui/ErrorAlert";
import { getVmYaml, getVmPod, simulateTwin } from "@/services/api";
import ExplainableCard from "@/components/intelligence/ExplainableCard";
import type { TwinSimulationResult } from "@/types";
import type { VmYamlResponse, VmPodDetails } from "@/types";

interface DevModePanelProps {
  vmId: string;
}

const DEV_TABS = [
  { id: "yaml", name: "YAML Spec" },
  { id: "pod", name: "Pod Details" },
  { id: "twin", name: "Digital Twin" },
] as const;

type DevTabId = (typeof DEV_TABS)[number]["id"];

function YamlTab({ vmId }: { vmId: string }) {
  const [data, setData] = useState<VmYamlResponse | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);

  const fetchYaml = useCallback(async () => {
    try {
      setError(null);
      setLoading(true);
      const res = await getVmYaml(vmId);
      setData(res);
    } catch {
      setError("Failed to load VM YAML");
    } finally {
      setLoading(false);
    }
  }, [vmId]);

  useEffect(() => {
    fetchYaml();
  }, [fetchYaml]);

  const handleCopy = async () => {
    if (!data?.yaml) return;
    try {
      await navigator.clipboard.writeText(data.yaml);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch {
      // Clipboard API may fail in some environments
    }
  };

  if (loading) return <LoadingSpinner message="Loading YAML..." />;
  if (error) return <ErrorAlert message={error} onDismiss={() => setError(null)} />;
  if (!data) return null;

  return (
    <div className="relative">
      <div className="absolute top-3 right-3 z-10">
        <button
          onClick={handleCopy}
          className="flex items-center gap-1.5 px-2.5 py-1.5 text-xs bg-surface-100 border border-primary-700/20 rounded text-slate-300 hover:text-white hover:bg-surface-50 transition-colors"
        >
          {copied ? (
            <>
              <Check className="h-3 w-3 text-success" />
              Copied
            </>
          ) : (
            <>
              <Copy className="h-3 w-3" />
              Copy
            </>
          )}
        </button>
      </div>
      <pre className="text-xs font-mono text-slate-300 whitespace-pre overflow-auto max-h-[600px] bg-surface-200 rounded-lg p-4">
        {data.yaml}
      </pre>
    </div>
  );
}

function PodTab({ vmId }: { vmId: string }) {
  const [pod, setPod] = useState<VmPodDetails | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [showAnnotations, setShowAnnotations] = useState(false);

  const fetchPod = useCallback(async () => {
    try {
      setError(null);
      setLoading(true);
      const res = await getVmPod(vmId);
      setPod(res);
    } catch {
      setError("Failed to load pod details");
    } finally {
      setLoading(false);
    }
  }, [vmId]);

  useEffect(() => {
    fetchPod();
  }, [fetchPod]);

  if (loading) return <LoadingSpinner message="Loading pod details..." />;
  if (error) return <ErrorAlert message={error} onDismiss={() => setError(null)} />;
  if (!pod) return null;

  const annotations = pod.annotations ? Object.entries(pod.annotations) : [];
  const labels = pod.labels ? Object.entries(pod.labels) : [];

  return (
    <div className="space-y-4">
      {/* Pod info */}
      <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
        <h4 className="text-sm font-semibold text-white mb-3">Pod Information</h4>
        <dl className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <div className="flex justify-between">
            <dt className="text-slate-400 text-sm">Pod Name</dt>
            <dd className="text-white text-sm font-mono">{pod.pod_name}</dd>
          </div>
          <div className="flex justify-between">
            <dt className="text-slate-400 text-sm">Phase</dt>
            <dd
              className={`text-sm font-medium ${
                pod.phase === "Running"
                  ? "text-success"
                  : pod.phase === "Failed"
                    ? "text-danger"
                    : "text-warning"
              }`}
            >
              {pod.phase}
            </dd>
          </div>
          {pod.node && (
            <div className="flex justify-between">
              <dt className="text-slate-400 text-sm">Node</dt>
              <dd className="text-white text-sm">{pod.node}</dd>
            </div>
          )}
          {pod.start_time && (
            <div className="flex justify-between">
              <dt className="text-slate-400 text-sm">Start Time</dt>
              <dd className="text-white text-sm">
                {new Date(pod.start_time).toLocaleString()}
              </dd>
            </div>
          )}
        </dl>
      </div>

      {/* Containers */}
      <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
        <h4 className="text-sm font-semibold text-white mb-3">
          Containers ({pod.containers.length})
        </h4>
        <div className="space-y-3">
          {pod.containers.map((container) => (
            <div key={container.name} className="bg-surface-200/50 rounded-lg p-3">
              <div className="flex items-center justify-between">
                <span className="text-sm text-white font-medium">{container.name}</span>
                <span
                  className={`text-xs px-2 py-0.5 rounded-full ${
                    container.ready
                      ? "bg-success/10 text-success"
                      : "bg-danger/10 text-danger"
                  }`}
                >
                  {container.ready ? "Ready" : "Not Ready"}
                </span>
              </div>
              <div className="mt-2 text-xs text-slate-500 font-mono">{container.image}</div>
              <div className="mt-1 text-xs text-slate-400">
                Restarts: {container.restart_count}
              </div>
            </div>
          ))}
        </div>
      </div>

      {/* Labels */}
      {labels.length > 0 && (
        <div className="bg-surface-100 rounded-lg border border-primary-700/20 p-4">
          <h4 className="text-sm font-semibold text-white mb-3">Labels</h4>
          <div className="flex flex-wrap gap-2">
            {labels.map(([key, value]) => (
              <span
                key={key}
                className="inline-flex items-center px-2 py-1 text-xs font-mono bg-surface-200/50 text-slate-300 rounded border border-primary-700/10"
              >
                <span className="text-primary-400">{key}</span>
                <span className="text-slate-500 mx-1">=</span>
                <span>{value}</span>
              </span>
            ))}
          </div>
        </div>
      )}

      {/* Annotations (collapsed) */}
      {annotations.length > 0 && (
        <div className="bg-surface-100 rounded-lg border border-primary-700/20">
          <button
            onClick={() => setShowAnnotations(!showAnnotations)}
            className="w-full flex items-center gap-2 p-4 text-left hover:bg-surface-200/30 transition-colors rounded-lg"
          >
            {showAnnotations ? (
              <ChevronDown className="h-4 w-4 text-slate-400" />
            ) : (
              <ChevronRight className="h-4 w-4 text-slate-400" />
            )}
            <h4 className="text-sm font-semibold text-white">
              Annotations ({annotations.length})
            </h4>
          </button>
          {showAnnotations && (
            <div className="px-4 pb-4 space-y-2">
              {annotations.map(([key, value]) => (
                <div key={key} className="text-xs font-mono">
                  <span className="text-primary-400">{key}</span>
                  <span className="text-slate-500">: </span>
                  <span className="text-slate-300 break-all">{value}</span>
                </div>
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  );
}

function TwinTab({ vmId }: { vmId: string }) {
  const [cpu, setCpu] = useState("4");
  const [mem, setMem] = useState("8");
  const [result, setResult] = useState<TwinSimulationResult | null>(null);
  const [loading, setLoading] = useState(false);

  const runSim = async () => {
    setLoading(true);
    try {
      const res = await simulateTwin({
        vm_id: vmId,
        cpu_cores: parseInt(cpu, 10) || undefined,
        memory_gi: parseFloat(mem) || undefined,
      });
      setResult(res);
    } catch {
      setResult(null);
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="space-y-4 max-w-lg">
      <p className="text-xs text-slate-500">What-if simulation — no changes applied to the cluster.</p>
      <div className="flex gap-3">
        <label className="text-sm text-slate-400">
          CPU
          <input
            type="number"
            value={cpu}
            onChange={(e) => setCpu(e.target.value)}
            className="block mt-1 w-20 px-2 py-1 rounded bg-surface-50 border border-primary-700/20 text-white text-sm"
          />
        </label>
        <label className="text-sm text-slate-400">
          Memory (Gi)
          <input
            type="number"
            value={mem}
            onChange={(e) => setMem(e.target.value)}
            className="block mt-1 w-20 px-2 py-1 rounded bg-surface-50 border border-primary-700/20 text-white text-sm"
          />
        </label>
        <button
          type="button"
          onClick={runSim}
          disabled={loading}
          className="self-end px-3 py-1.5 rounded bg-primary-600 text-white text-sm disabled:opacity-50"
        >
          {loading ? "Simulating…" : "Simulate"}
        </button>
      </div>
      {result && (
        <div className="text-sm space-y-2">
          <div className="text-slate-300">
            CPU throttle risk: {(result.cpu_throttle_risk * 100).toFixed(0)}% · Memory pressure:{" "}
            {(result.memory_pressure_risk * 100).toFixed(0)}%
          </div>
          {result.recommendations.map((rec, i) => (
            <ExplainableCard key={i} rec={rec} compact />
          ))}
        </div>
      )}
    </div>
  );
}

export default function DevModePanel({ vmId }: DevModePanelProps) {
  const [activeTab, setActiveTab] = useState<DevTabId>("yaml");

  return (
    <div>
      {/* Sub-tabs */}
      <div className="flex gap-2 mb-4">
        {DEV_TABS.map((tab) => (
          <button
            key={tab.id}
            onClick={() => setActiveTab(tab.id)}
            className={`px-3 py-1.5 text-sm rounded-md transition-colors ${
              activeTab === tab.id
                ? "bg-primary-500/15 text-primary-400 font-medium"
                : "text-slate-400 hover:bg-surface-50 hover:text-slate-200"
            }`}
          >
            {tab.name}
          </button>
        ))}
      </div>

      {/* Tab content */}
      {activeTab === "yaml" && <YamlTab vmId={vmId} />}
      {activeTab === "pod" && <PodTab vmId={vmId} />}
      {activeTab === "twin" && <TwinTab vmId={vmId} />}
    </div>
  );
}
