// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState } from "react";
import { Play, Copy, Check, Terminal, Route, Hash } from "lucide-react";
import PageHeader from "@/components/PageHeader";
import SectionCard from "@/components/ui/SectionCard";
import StatTile from "@/components/ui/StatTile";
import { INPUT_FIELD_CLASS, SURFACE_PANEL_CLASS } from "@/utils/formClasses";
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

  const responseLines = response ? response.split("\n").length : 0;

  return (
    <div className="animate-fade-in space-y-6">
      <PageHeader
        title="API Playground"
        subtitle="Test API endpoints interactively"
        icon={<Terminal className="h-7 w-7" />}
      />

      <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
        <StatTile label="Presets" value={ENDPOINTS.length} hint="Quick-select endpoints" icon={Route} />
        <StatTile
          label="Last status"
          value={statusCode ?? "—"}
          hint={statusCode != null ? (statusCode < 400 ? "Success" : "Error") : "No request yet"}
          icon={Hash}
          tone={statusCode == null ? "default" : statusCode < 400 ? "success" : "danger"}
        />
        <StatTile label="Method" value={method} hint="Current HTTP verb" icon={Terminal} tone="info" />
        <StatTile
          label="Response lines"
          value={response ? responseLines : "—"}
          hint={response ? "Formatted JSON body" : "Run a request"}
          icon={Terminal}
        />
      </div>

      <SectionCard
        title="Quick select"
        description="Jump to a common endpoint preset."
        icon={<Route className="h-4 w-4" />}
      >
        <div className={`${SURFACE_PANEL_CLASS} flex flex-wrap gap-2`}>
          {ENDPOINTS.map((ep) => (
            <button
              key={ep.path + ep.method}
              onClick={() => { setMethod(ep.method); setPath(ep.path); setBody(ep.method === "POST" ? '{"prompt":"test"}' : ""); }}
              className={`px-3 py-1.5 text-xs rounded-lg border transition-colors ${
                path === ep.path ? "bg-primary-600/20 text-primary-400 border-primary-600/30" : "bg-slate-800/60 text-slate-400 border-slate-600/40 hover:text-white"
              }`}
            >
              <span className={`font-mono mr-1 ${ep.method === "GET" ? "text-green-400" : "text-yellow-400"}`}>{ep.method}</span>
              {ep.label}
            </button>
          ))}
        </div>
      </SectionCard>

      <SectionCard
        title="Request builder"
        description="Configure method, path, and optional JSON body."
        icon={<Terminal className="h-4 w-4" />}
      >
        <div className="space-y-3">
          <div className="flex gap-2">
            <select value={method} onChange={(e) => setMethod(e.target.value)}
              className={`${INPUT_FIELD_CLASS} text-sm w-24`}>
              <option>GET</option><option>POST</option><option>PUT</option><option>DELETE</option>
            </select>
            <input type="text" value={path} onChange={(e) => setPath(e.target.value)}
              placeholder="/api/v1/..." className={`${INPUT_FIELD_CLASS} flex-1 text-sm font-mono`} />
            <button onClick={execute} disabled={loading}
              className="flex items-center gap-2 px-4 py-2 bg-primary-600 text-white rounded hover:bg-primary-500 transition-colors disabled:opacity-50">
              <Play className={`w-4 h-4 ${loading ? "animate-pulse" : ""}`} />
              {loading ? "Running..." : "Send"}
            </button>
          </div>

          {method !== "GET" && (
            <textarea value={body} onChange={(e) => setBody(e.target.value)}
              placeholder='{"key": "value"}' rows={4}
              className={`${INPUT_FIELD_CLASS} font-mono resize-y min-h-[6rem]`} />
          )}
        </div>
      </SectionCard>

      {response !== null && (
        <SectionCard
          title="Response"
          description="Raw JSON returned by the API."
          icon={<Terminal className="h-4 w-4" />}
          badge={
            <span className={`text-xs px-2 py-0.5 rounded ${
              statusCode && statusCode < 400 ? "bg-green-500/10 text-green-400" : "bg-red-500/10 text-red-400"
            }`}>
              {statusCode}
            </span>
          }
          actions={
            <button onClick={copyResponse} className="flex items-center gap-1 text-xs text-slate-400 hover:text-white transition-colors">
              {copied ? <Check className="w-3.5 h-3.5 text-green-400" /> : <Copy className="w-3.5 h-3.5" />}
              {copied ? "Copied" : "Copy"}
            </button>
          }
        >
          <pre className="text-sm text-slate-300 font-mono overflow-auto max-h-[500px] whitespace-pre-wrap">{response}</pre>
        </SectionCard>
      )}
    </div>
  );
}
