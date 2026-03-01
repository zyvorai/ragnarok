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
        <div className="border border-green-500/50 rounded-lg p-6 bg-green-500/10">
          <h3 className="font-bold mb-2 text-slate-300">Success Rate</h3>
          <p className="text-3xl font-bold text-green-400">91%</p>
          <p className="text-sm text-slate-400 mt-1">Issues auto-resolved</p>
        </div>
        <div className="border border-blue-500/50 rounded-lg p-6 bg-blue-500/10">
          <h3 className="font-bold mb-2 text-slate-300">Response Time</h3>
          <p className="text-3xl font-bold text-blue-400">&lt;500ms</p>
          <p className="text-sm text-slate-400 mt-1">Detection to action</p>
        </div>
        <div className="border border-purple-500/50 rounded-lg p-6 bg-purple-500/10">
          <h3 className="font-bold mb-2 text-slate-300">Downtime Reduction</h3>
          <p className="text-3xl font-bold text-purple-400">91%</p>
          <p className="text-sm text-slate-400 mt-1">Compared to manual</p>
        </div>
      </div>

      <div className="space-y-4">
        <h3 className="font-bold text-lg text-white">Healing Capabilities</h3>
        {capabilities.map((cap) => (
          <div key={cap.title} className="border border-slate-600 rounded-lg p-4">
            <div className="flex items-start gap-3">
              <CheckCircle className="h-5 w-5 text-green-400 flex-shrink-0 mt-0.5" />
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
