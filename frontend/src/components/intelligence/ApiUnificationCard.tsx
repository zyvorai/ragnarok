// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import {
  executeGraphQlQuery,
  getApiUnificationGrpc,
  getApiUnificationSchema,
  getApiUnificationSnapshot,
} from "@/services/api";

export default function ApiUnificationCard() {
  const [snapshot, setSnapshot] = useState<Record<string, unknown> | null>(null);
  const [schema, setSchema] = useState<string>("");
  const [grpc, setGrpc] = useState<Record<string, unknown> | null>(null);
  const [query, setQuery] = useState("{ health { status version } }");
  const [result, setResult] = useState<string>("");
  const [status, setStatus] = useState<string | null>(null);

  const refresh = useCallback(() => {
    void Promise.all([
      getApiUnificationSnapshot().then(setSnapshot).catch(() => null),
      getApiUnificationSchema()
        .then((s) => setSchema(String(s.schema ?? "")))
        .catch(() => setSchema("")),
      getApiUnificationGrpc().then(setGrpc).catch(() => null),
    ]);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const runQuery = async () => {
    setStatus(null);
    try {
      const data = await executeGraphQlQuery({ query });
      setResult(JSON.stringify(data, null, 2));
      setStatus("Query executed");
    } catch {
      setStatus("Query failed");
    }
  };

  return (
    <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-6 space-y-4">
      <div className="flex items-center justify-between gap-4">
        <div>
          <h3 className="text-lg font-semibold text-white">API unification (phases 701–710)</h3>
          <p className="text-sm text-slate-400">GraphQL gateway + gRPC status for platform catalog</p>
        </div>
        <button
          type="button"
          onClick={refresh}
          className="px-3 py-1.5 text-sm rounded-lg bg-slate-800 text-slate-200 hover:bg-slate-700"
        >
          Refresh
        </button>
      </div>

      {snapshot && (
        <div className="grid grid-cols-2 md:grid-cols-3 gap-3 text-sm">
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">GraphQL</div>
            <div className="text-sky-300 font-medium">{String(snapshot.graphqlPath ?? "/graphql")}</div>
          </div>
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">Queries</div>
            <div className="text-white font-medium">
              {Array.isArray(snapshot.supportedQueries)
                ? (snapshot.supportedQueries as string[]).join(", ")
                : "health, phaseCatalog"}
            </div>
          </div>
          <div className="rounded-lg bg-slate-950/80 p-3">
            <div className="text-slate-500">gRPC enabled</div>
            <div className="text-white font-medium">{grpc ? String(grpc.enabled ?? false) : "—"}</div>
          </div>
        </div>
      )}

      {schema && (
        <div className="rounded-lg border border-sky-900/40 bg-sky-950/20 p-4 text-xs">
          <div className="text-sky-300 font-medium mb-2">Schema</div>
          <pre className="text-slate-300 overflow-x-auto whitespace-pre-wrap">{schema}</pre>
        </div>
      )}

      <div>
        <h4 className="text-sm font-medium text-slate-300 mb-2">Run GraphQL query</h4>
        <textarea
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          rows={3}
          className="w-full rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white font-mono"
        />
        <button
          type="button"
          onClick={() => void runQuery()}
          className="mt-2 px-3 py-2 text-sm rounded-lg bg-sky-700 text-white hover:bg-sky-600"
        >
          Execute
        </button>
        {status && <p className="text-xs text-slate-400 mt-1">{status}</p>}
        {result && (
          <pre className="mt-2 text-xs text-slate-300 overflow-x-auto bg-slate-950/80 p-3 rounded-lg">
            {result}
          </pre>
        )}
      </div>
    </div>
  );
}
