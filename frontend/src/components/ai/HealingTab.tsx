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
      <h2 className="text-xl font-bold text-gray-900 mb-4">AI Auto-Healer</h2>
      <p className="text-gray-600 mb-6">
        Self-healing infrastructure with 91% success rate and &lt;500ms response
        time.
      </p>

      <div className="grid grid-cols-1 md:grid-cols-3 gap-6 mb-6">
        <div className="border border-green-200 rounded-lg p-6 bg-green-50">
          <h3 className="font-bold mb-2">Success Rate</h3>
          <p className="text-3xl font-bold text-green-600">91%</p>
          <p className="text-sm text-gray-600 mt-1">Issues auto-resolved</p>
        </div>
        <div className="border border-blue-200 rounded-lg p-6 bg-blue-50">
          <h3 className="font-bold mb-2">Response Time</h3>
          <p className="text-3xl font-bold text-blue-600">&lt;500ms</p>
          <p className="text-sm text-gray-600 mt-1">Detection to action</p>
        </div>
        <div className="border border-purple-200 rounded-lg p-6 bg-purple-50">
          <h3 className="font-bold mb-2">Downtime Reduction</h3>
          <p className="text-3xl font-bold text-purple-600">91%</p>
          <p className="text-sm text-gray-600 mt-1">Compared to manual</p>
        </div>
      </div>

      <div className="space-y-4">
        <h3 className="font-bold text-lg">Healing Capabilities</h3>
        {capabilities.map((cap) => (
          <div key={cap.title} className="border border-gray-200 rounded-lg p-4">
            <div className="flex items-start gap-3">
              <CheckCircle className="h-5 w-5 text-green-600 flex-shrink-0 mt-0.5" />
              <div>
                <p className="font-medium">{cap.title}</p>
                <p className="text-sm text-gray-600">{cap.description}</p>
              </div>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
