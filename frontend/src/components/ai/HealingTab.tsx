// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { CheckCircle } from "lucide-react";

const capabilities = [
  {
    title: "Crashed VMs",
    description: "Automatic restart with state preservation",
  },
  {
    title: "Out of Memory (OOM) Errors",
    description: "Auto-restart and memory scaling (2x allocation)",
  },
  {
    title: "High Resource Usage",
    description: "Proactive scaling before critical threshold",
  },
  {
    title: "Disk Full Issues",
    description: "Cleanup old logs and temp files automatically",
  },
  {
    title: "Network Connectivity Problems",
    description: "Reset network interfaces and reconnect",
  },
];

export default function HealingTab() {
  return (
    <div>
      <h2 className="text-xl font-bold text-white mb-4">AI Auto-Healer</h2>
      <p className="text-slate-400 mb-6">
        Self-healing infrastructure with 91% success rate and &lt;500ms response
        time.
      </p>

      <div className="grid grid-cols-1 md:grid-cols-3 gap-6 mb-6">
        <div className="border border-success/50 rounded-lg p-6 bg-success/10">
          <h3 className="font-bold mb-2 text-slate-300">Success Rate</h3>
          <p className="text-3xl font-bold text-success">91%</p>
          <p className="text-sm text-slate-400 mt-1">Issues auto-resolved</p>
        </div>
        <div className="border border-info/50 rounded-lg p-6 bg-info/10">
          <h3 className="font-bold mb-2 text-slate-300">Response Time</h3>
          <p className="text-3xl font-bold text-info">&lt;500ms</p>
          <p className="text-sm text-slate-400 mt-1">Detection to action</p>
        </div>
        <div className="border border-primary-500/50 rounded-lg p-6 bg-primary-500/10">
          <h3 className="font-bold mb-2 text-slate-300">Downtime Reduction</h3>
          <p className="text-3xl font-bold text-primary-400">91%</p>
          <p className="text-sm text-slate-400 mt-1">Compared to manual</p>
        </div>
      </div>

      <div className="space-y-4">
        <h3 className="font-bold text-lg text-white">Healing Capabilities</h3>
        {capabilities.map((cap) => (
          <div key={cap.title} className="border border-primary-700/20 rounded-lg p-4">
            <div className="flex items-start gap-3">
              <CheckCircle className="h-5 w-5 text-success flex-shrink-0 mt-0.5" />
              <div>
                <p className="font-medium text-white">{cap.title}</p>
                <p className="text-sm text-slate-400">{cap.description}</p>
              </div>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
