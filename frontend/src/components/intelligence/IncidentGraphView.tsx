// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useMemo, useState } from "react";
import {
  ReactFlow,
  Background,
  Controls,
  type Node,
  type Edge,
  Position,
} from "@xyflow/react";
import "@xyflow/react/dist/style.css";
import { getIncidentGraph } from "@/services/api";
import type { IncidentGraph } from "@/types";
import LoadingSpinner from "@/components/ui/LoadingSpinner";

const KIND_COLORS: Record<string, string> = {
  incident: "#ef4444",
  vm: "#3b82f6",
  node: "#8b5cf6",
  event: "#64748b",
  pvc: "#f59e0b",
};

interface IncidentGraphViewProps {
  incidentId: string;
}

export default function IncidentGraphView({ incidentId }: IncidentGraphViewProps) {
  const [graph, setGraph] = useState<IncidentGraph | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    (async () => {
      try {
        const g = await getIncidentGraph(incidentId);
        if (!cancelled) setGraph(g);
      } catch {
        if (!cancelled) setError("Failed to load incident graph");
      } finally {
        if (!cancelled) setLoading(false);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [incidentId]);

  const nodes: Node[] = useMemo(() => {
    if (!graph) return [];
    return graph.nodes.map((n, i) => ({
      id: n.id,
      data: { label: n.label },
      position: { x: (i % 4) * 180, y: Math.floor(i / 4) * 100 },
      style: {
        background: KIND_COLORS[n.kind] ?? "#334155",
        color: "#fff",
        border: "none",
        borderRadius: 8,
        fontSize: 11,
        padding: 8,
      },
      sourcePosition: Position.Right,
      targetPosition: Position.Left,
    }));
  }, [graph]);

  const edges: Edge[] = useMemo(() => {
    if (!graph) return [];
    return graph.edges.map((e, i) => ({
      id: `e-${i}`,
      source: e.from,
      target: e.to,
      label: e.relation,
      style: { stroke: "#64748b" },
    }));
  }, [graph]);

  if (loading) return <LoadingSpinner className="py-8" />;
  if (error) return <p className="text-danger text-sm">{error}</p>;
  if (!graph) return null;

  return (
    <div className="h-80 rounded-lg border border-primary-700/20 bg-surface-50">
      <ReactFlow nodes={nodes} edges={edges} fitView proOptions={{ hideAttribution: true }}>
        <Background color="#334155" gap={16} />
        <Controls />
      </ReactFlow>
    </div>
  );
}
