import type { NlpResponse } from "@/types";

interface NlpTabProps {
  nlpPrompt: string;
  setNlpPrompt: (v: string) => void;
  nlpResponse: NlpResponse | null;
  loading: boolean;
  onSubmit: (e: React.FormEvent) => void;
}

export default function NlpTab({
  nlpPrompt,
  setNlpPrompt,
  nlpResponse,
  loading,
  onSubmit,
}: NlpTabProps) {
  return (
    <div>
      <h2 className="text-xl font-bold text-gray-900 mb-4">
        Natural Language VM Provisioning
      </h2>
      <p className="text-gray-600 mb-6">
        Describe your VM requirements in plain English and let AI convert it to
        specifications.
      </p>

      <form onSubmit={onSubmit} className="mb-6">
        <label className="block text-sm font-medium text-gray-700 mb-2">
          What kind of VM do you need?
        </label>
        <div className="flex gap-3">
          <input
            type="text"
            value={nlpPrompt}
            onChange={(e) => setNlpPrompt(e.target.value)}
            placeholder='Try: "Create an Ubuntu 22.04 VM with 8GB RAM and 4 cores named web-server"'
            className="flex-1 px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-purple-500 focus:border-transparent"
          />
          <button
            type="submit"
            disabled={loading}
            className="px-6 py-2 bg-purple-600 text-white rounded-lg hover:bg-purple-700 disabled:opacity-50"
          >
            {loading ? "Processing..." : "Parse"}
          </button>
        </div>
      </form>

      {nlpResponse && (
        <div className="border border-purple-200 rounded-lg p-6 bg-purple-50">
          <div className="flex items-center justify-between mb-4">
            <h3 className="font-bold text-lg">AI Understanding</h3>
            <span className="px-3 py-1 bg-purple-600 text-white text-sm rounded-full">
              {nlpResponse.confidence.toFixed(0)}% confidence
            </span>
          </div>

          <div className="space-y-4">
            <div>
              <p className="text-sm font-medium text-gray-700 mb-1">Intent:</p>
              <p className="text-gray-900">{nlpResponse.understood_intent}</p>
            </div>

            <div>
              <p className="text-sm font-medium text-gray-700 mb-1">
                Parsed Specifications:
              </p>
              <div className="bg-white rounded p-3 space-y-1">
                {nlpResponse.parsed_request.name && (
                  <p>
                    <span className="font-medium">Name:</span>{" "}
                    {nlpResponse.parsed_request.name}
                  </p>
                )}
                {nlpResponse.parsed_request.cpu && (
                  <p>
                    <span className="font-medium">CPU:</span>{" "}
                    {nlpResponse.parsed_request.cpu} cores
                  </p>
                )}
                {nlpResponse.parsed_request.memory && (
                  <p>
                    <span className="font-medium">Memory:</span>{" "}
                    {nlpResponse.parsed_request.memory}
                  </p>
                )}
                {nlpResponse.parsed_request.image && (
                  <p>
                    <span className="font-medium">Image:</span>{" "}
                    {nlpResponse.parsed_request.image}
                  </p>
                )}
              </div>
            </div>

            {nlpResponse.warnings.length > 0 && (
              <div>
                <p className="text-sm font-medium text-yellow-700 mb-1">
                  Warnings:
                </p>
                <ul className="list-disc list-inside text-gray-700">
                  {nlpResponse.warnings.map((warning, idx) => (
                    <li key={idx}>{warning}</li>
                  ))}
                </ul>
              </div>
            )}

            <div>
              <p className="text-sm font-medium text-gray-700 mb-1">
                Suggested Command:
              </p>
              <code className="block bg-gray-900 text-green-400 p-3 rounded text-sm overflow-x-auto">
                {nlpResponse.suggested_command}
              </code>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
