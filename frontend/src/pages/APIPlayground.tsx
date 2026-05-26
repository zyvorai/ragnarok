// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState } from "react";
import { Play, Copy, Check } from "lucide-react";
import api from "@/services/api";

const ENDPOINTS = [
  { method: "GET", path: "/vms", label: "List VMs" },
  { method: "GET", path: "/networks", label: "List Networks" },
  { method: "GET", path: "/storage/volumes", label: "List Volumes" },
  { method: "GET", path: "/metrics/cluster", label: "Cluster Metrics" },
  { method: "GET", path: "/plugins", label: "List Plugins" },
  { method: "GET", path: "/network-policies", label: "List NetworkPolicies" },
  { method: "GET", path: "/network-observability/aggregates", label: "Net observability aggregates" },
  { method: "GET", path: "/ipam/vmi-ips", label: "IPAM VMI IPs" },
  { method: "GET", path: "/ipam/service-ips", label: "IPAM Service IPs" },
  { method: "GET", path: "/ipam/metallb-pools", label: "IPAM MetalLB pools" },
  { method: "GET", path: "/audit?limit=10", label: "Audit Log" },
  { method: "GET", path: "/incidents", label: "Incidents" },
  { method: "GET", path: "/security/report", label: "Security Report" },
  { method: "GET", path: "/topology", label: "Cluster Topology" },
  { method: "GET", path: "/auth/config", label: "Auth Config" },
  { method: "POST", path: "/ai/nlp/parse", label: "AI NLP Parse" },
  { method: "GET", path: "/ai/cost/cluster-report", label: "AI Cost Report" },
  { method: "GET", path: "/ai/heal/stats", label: "AI Healing Stats" },
];

export default function APIPlayground() {
  const [method, setMethod] = useState("GET");
  const [path, setPath] = useState("/vms");
  const [body, setBody] = useState("");
  const [response, setResponse] = useState<string | null>(null);
  const [statusCode, setStatusCode] = useState<number | null>(null);
  const [loading, setLoading] = useState(false);
  const [copied, setCopied] = useState(false);

  const execute = async () => {
    setLoading(true);
    setResponse(null);
    try {
      const config: Record<string, unknown> = {};
      if (body && method !== "GET") {
        try { config.data = JSON.parse(body); } catch { config.data = body; }
      }
      const res = await api.request({ method, url: path, ...config });
      setStatusCode(res.status);
      setResponse(JSON.stringify(res.data, null, 2));
    } catch (e: unknown) {
      const err = e as { response?: { status?: number; data?: unknown }; message?: string };
      setStatusCode(err.response?.status || 0);
      setResponse(JSON.stringify(err.response?.data || { error: err.message }, null, 2));
    } finally {
      setLoading(false);
    }
  };

  const copyResponse = () => {
    if (response) {
      navigator.clipboard.writeText(response);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    }
  };

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-bold text-white">API Playground</h2>
        <p className="text-sm text-slate-400 mt-1">Test API endpoints interactively</p>
      </div>

      {/* Quick select */}
      <div className="flex flex-wrap gap-2">
        {ENDPOINTS.map((ep) => (
          <button
            key={ep.path + ep.method}
            onClick={() => { setMethod(ep.method); setPath(ep.path); setBody(ep.method === "POST" ? '{"prompt":"test"}' : ""); }}
            className={`px-3 py-1.5 text-xs rounded-lg border transition-colors ${
              path === ep.path ? "bg-primary-600/20 text-primary-400 border-primary-600/30" : "bg-surface-50 text-slate-400 border-primary-700/20 hover:text-white"
            }`}
          >
            <span className={`font-mono mr-1 ${ep.method === "GET" ? "text-green-400" : "text-yellow-400"}`}>{ep.method}</span>
            {ep.label}
          </button>
        ))}
      </div>

      {/* Request builder */}
      <div className="bg-surface-100 border border-primary-700/20 rounded-lg p-4 space-y-3">
        <div className="flex gap-2">
          <select value={method} onChange={(e) => setMethod(e.target.value)}
            className="bg-surface-200 border border-primary-700/20 rounded px-3 py-2 text-sm text-white w-24">
            <option>GET</option><option>POST</option><option>PUT</option><option>DELETE</option>
          </select>
          <input type="text" value={path} onChange={(e) => setPath(e.target.value)}
            placeholder="/api/v1/..." className="flex-1 bg-surface-200 border border-primary-700/20 rounded px-3 py-2 text-sm text-white font-mono" />
          <button onClick={execute} disabled={loading}
            className="flex items-center gap-2 px-4 py-2 bg-primary-600 text-white rounded hover:bg-primary-500 transition-colors disabled:opacity-50">
            <Play className={`w-4 h-4 ${loading ? "animate-pulse" : ""}`} />
            {loading ? "Running..." : "Send"}
          </button>
        </div>

        {method !== "GET" && (
          <textarea value={body} onChange={(e) => setBody(e.target.value)}
            placeholder='{"key": "value"}' rows={4}
            className="w-full bg-surface-200 border border-primary-700/20 rounded px-3 py-2 text-sm text-white font-mono resize-y" />
        )}
      </div>

      {/* Response */}
      {response !== null && (
        <div className="bg-surface-100 border border-primary-700/20 rounded-lg overflow-hidden">
          <div className="flex items-center justify-between px-4 py-2 bg-surface-50 border-b border-primary-700/20">
            <div className="flex items-center gap-2">
              <span className="text-xs text-slate-400">Response</span>
              <span className={`text-xs px-2 py-0.5 rounded ${
                statusCode && statusCode < 400 ? "bg-green-500/10 text-green-400" : "bg-red-500/10 text-red-400"
              }`}>
                {statusCode}
              </span>
            </div>
            <button onClick={copyResponse} className="flex items-center gap-1 text-xs text-slate-400 hover:text-white transition-colors">
              {copied ? <Check className="w-3.5 h-3.5 text-green-400" /> : <Copy className="w-3.5 h-3.5" />}
              {copied ? "Copied" : "Copy"}
            </button>
          </div>
          <pre className="p-4 text-sm text-slate-300 font-mono overflow-auto max-h-[500px] whitespace-pre-wrap">{response}</pre>
        </div>
      )}
    </div>
  );
}
