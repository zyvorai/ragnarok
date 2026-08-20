// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useZyraContext } from "@/contexts/ZyraContext";
import type { ZyraAgentId } from "@/types";

const AGENTS: { id: ZyraAgentId; label: string }[] = [
  { id: "auto", label: "Auto" },
  { id: "architect", label: "Architect" },
  { id: "devops", label: "DevOps" },
  { id: "kubernetes", label: "Kubernetes" },
  { id: "security", label: "Security" },
  { id: "sre", label: "SRE" },
  { id: "cost", label: "Cost" },
  { id: "ai_engineer", label: "AI Engineer" },
];

export default function ZyraAgentSelector() {
  const { selectedAgent, setSelectedAgent } = useZyraContext();

  return (
    <select
      value={selectedAgent}
      onChange={(e) => setSelectedAgent(e.target.value as ZyraAgentId)}
      className="zyra-agent-select text-xs"
      aria-label="Zyra agent"
    >
      {AGENTS.map((a) => (
        <option key={a.id} value={a.id}>
          {a.label}
        </option>
      ))}
    </select>
  );
}
