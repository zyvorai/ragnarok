// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import {
  ReactFlow,
  Controls,
  Background,
  BackgroundVariant,
  useNodesState,
  useEdgesState,
  type Node,
  type Edge,
  MarkerType,
} from "@xyflow/react";
import "@xyflow/react/dist/style.css";
import { Server, Monitor, HardDrive, Database, Network, Box } from "lucide-react";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import ErrorAlert from "@/components/ui/ErrorAlert";
import { getVmTopology, getClusterTopology } from "@/services/api";
import type { TopologyGraph, TopologyNode } from "@/types";

interface VmTopologyGraphProps {
  vmId?: string;
}

function getBorderColor(nodeType: string): string {
  switch (nodeType) {
    case "vm":
      return "border-primary-500";
    case "k8s_node":
      return "border-success";
    case "pvc":
      return "border-info";
    case "storageclass":
      return "border-primary-500";
    case "network":
      return "border-[#64dcdc]";
    case "pod":
      return "border-warning";
    default:
      return "border-slate-500";
  }
}

function getIcon(nodeType: string) {
  const iconClass = "h-3.5 w-3.5";
  switch (nodeType) {
    case "vm":
      return <Server className={`${iconClass} text-primary-500`} />;
    case "k8s_node":
      return <Monitor className={`${iconClass} text-success`} />;
    case "pvc":
      return <HardDrive className={`${iconClass} text-info`} />;
    case "storageclass":
      return <Database className={`${iconClass} text-primary-500`} />;
    case "network":
      return <Network className={`${iconClass} text-[#64dcdc]`} />;
    case "pod":
      return <Box className={`${iconClass} text-warning`} />;
    default:
      return <Box className={`${iconClass} text-slate-400`} />;
  }
}

interface TopologyNodeData {
  label: string;
  nodeType: string;
  status?: string;
  [key: string]: unknown;
}

function TopologyNodeRenderer({ data }: { data: TopologyNodeData }) {
  return (
    <div
      className={`px-3 py-2 rounded-lg border-2 bg-surface-100 min-w-[120px] text-center ${getBorderColor(data.nodeType)}`}
    >
      <div className="flex items-center gap-2 justify-center">
        {getIcon(data.nodeType)}
        <span className="text-xs font-medium text-white">{data.label}</span>
      </div>
      {data.status && (
        <span className="text-[10px] text-slate-500 mt-0.5 block">{data.status}</span>
      )}
    </div>
  );
}

const nodeTypes = {
  topology: TopologyNodeRenderer,
};

function layoutNodes(topoNodes: TopologyNode[]): Node<TopologyNodeData>[] {
  // Group nodes by type
  const groups: Record<string, TopologyNode[]> = {};
  for (const n of topoNodes) {
    const t = n.node_type;
    if (!groups[t]) groups[t] = [];
    groups[t].push(n);
  }

  // Layout rows: k8s_node top, vm center, pod center-below, pvc/storageclass bottom, network right
  const typeRows: Record<string, number> = {
    k8s_node: 0,
    vm: 1,
    pod: 2,
    pvc: 3,
    storageclass: 4,
    network: 1,
  };

  const NODE_WIDTH = 180;
  const NODE_HEIGHT = 80;
  const HORIZONTAL_GAP = 40;
  const VERTICAL_GAP = 100;

  // Separate network nodes to place on the right
  const leftTypes = ["k8s_node", "vm", "pod", "pvc", "storageclass"];
  const rightTypes = ["network"];

  // Find max count in left groups for centering
  let maxLeftCount = 0;
  for (const t of leftTypes) {
    if (groups[t]) maxLeftCount = Math.max(maxLeftCount, groups[t].length);
  }

  const result: Node<TopologyNodeData>[] = [];

  // Layout left-side groups
  for (const t of leftTypes) {
    const items = groups[t] || [];
    const row = typeRows[t] ?? 2;
    const totalWidth = items.length * (NODE_WIDTH + HORIZONTAL_GAP) - HORIZONTAL_GAP;
    const maxWidth = maxLeftCount * (NODE_WIDTH + HORIZONTAL_GAP) - HORIZONTAL_GAP;
    const offsetX = (maxWidth - totalWidth) / 2;

    items.forEach((n, i) => {
      result.push({
        id: n.id,
        type: "topology",
        position: {
          x: offsetX + i * (NODE_WIDTH + HORIZONTAL_GAP),
          y: row * (NODE_HEIGHT + VERTICAL_GAP),
        },
        data: {
          label: n.label,
          nodeType: n.node_type,
          status: n.status,
        },
      });
    });
  }

  // Layout right-side (network) nodes
  const rightX = (maxLeftCount || 1) * (NODE_WIDTH + HORIZONTAL_GAP) + 60;
  for (const t of rightTypes) {
    const items = groups[t] || [];
    items.forEach((n, i) => {
      result.push({
        id: n.id,
        type: "topology",
        position: {
          x: rightX,
          y: i * (NODE_HEIGHT + VERTICAL_GAP) + (NODE_HEIGHT + VERTICAL_GAP), // align with VM row
        },
        data: {
          label: n.label,
          nodeType: n.node_type,
          status: n.status,
        },
      });
    });
  }

  // Place any unknown types below everything
  const knownTypes = new Set([...leftTypes, ...rightTypes]);
  const unknownTypes = Object.keys(groups).filter((t) => !knownTypes.has(t));
  let unknownRow = 5;
  for (const t of unknownTypes) {
    const items = groups[t];
    items.forEach((n, i) => {
      result.push({
        id: n.id,
        type: "topology",
        position: {
          x: i * (NODE_WIDTH + HORIZONTAL_GAP),
          y: unknownRow * (NODE_HEIGHT + VERTICAL_GAP),
        },
        data: {
          label: n.label,
          nodeType: n.node_type,
          status: n.status,
        },
      });
    });
    unknownRow++;
  }

  return result;
}

export default function VmTopologyGraph({ vmId }: VmTopologyGraphProps) {
  const [nodes, setNodes, onNodesChange] = useNodesState<Node<TopologyNodeData>>([]);
  const [edges, setEdges, onEdgesChange] = useEdgesState<Edge>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const fetchTopology = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      let topology: TopologyGraph;
      if (vmId) {
        topology = await getVmTopology(vmId);
      } else {
        topology = await getClusterTopology();
      }

      const flowNodes = layoutNodes(topology.nodes);
      const flowEdges: Edge[] = topology.edges.map((e, i) => ({
        id: `edge-${i}`,
        source: e.source,
        target: e.target,
        type: "smoothstep",
        animated: true,
        label: e.label,
        style: { stroke: "#374151" },
        labelStyle: { fill: "#94a3b8", fontSize: 10 },
        markerEnd: {
          type: MarkerType.ArrowClosed,
          color: "#374151",
        },
      }));

      setNodes(flowNodes);
      setEdges(flowEdges);
    } catch {
      setError("Failed to load topology data");
    } finally {
      setLoading(false);
    }
  }, [vmId, setNodes, setEdges]);

  useEffect(() => {
    fetchTopology();
  }, [fetchTopology]);

  if (loading) return <LoadingSpinner message="Loading topology..." />;
  if (error) return <ErrorAlert message={error} onDismiss={() => setError(null)} />;

  return (
    <div className="h-[500px] w-full rounded-lg border border-primary-700/20 bg-surface-100">
      <ReactFlow
        nodes={nodes}
        edges={edges}
        onNodesChange={onNodesChange}
        onEdgesChange={onEdgesChange}
        nodeTypes={nodeTypes}
        fitView
        proOptions={{ hideAttribution: true }}
        style={{ background: "transparent" }}
      >
        <Controls
          position="bottom-right"
          style={{ background: "#121722", border: "1px solid rgba(222,115,86,0.2)", borderRadius: 8 }}
        />
        <Background variant={BackgroundVariant.Dots} color="#1e293b" gap={20} size={1} />
      </ReactFlow>
    </div>
  );
}
