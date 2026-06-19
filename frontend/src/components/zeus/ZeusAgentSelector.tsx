// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useZeusContext } from "@/contexts/ZeusContext";
import type { ZeusAgentId } from "@/types";

const AGENTS: { id: ZeusAgentId; label: string }[] = [
  { id: "auto", label: "Auto" },
  { id: "architect", label: "Architect" },
  { id: "devops", label: "DevOps" },
  { id: "kubernetes", label: "Kubernetes" },
  { id: "security", label: "Security" },
  { id: "sre", label: "SRE" },
  { id: "cost", label: "Cost" },
  { id: "ai_engineer", label: "AI Engineer" },
];

export default function ZeusAgentSelector() {
  const { selectedAgent, setSelectedAgent } = useZeusContext();

  return (
    <select
      value={selectedAgent}
      onChange={(e) => setSelectedAgent(e.target.value as ZeusAgentId)}
      className="zeus-agent-select text-xs"
      aria-label="Zeus agent"
    >
      {AGENTS.map((a) => (
        <option key={a.id} value={a.id}>
          {a.label}
        </option>
      ))}
    </select>
  );
}
