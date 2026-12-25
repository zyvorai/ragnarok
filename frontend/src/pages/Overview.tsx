// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import PageHeader from "@/components/PageHeader";
import EditorialPage from "@/components/editorial/EditorialPage";
import SectionCard from "@/components/ui/SectionCard";
import { checkDigest, getInventory } from "@/services/api";
import { getApiErrorMessage } from "@/utils/apiError";
import { INPUT_FIELD_CLASS, TABLE_TH_CLASS } from "@/utils/formClasses";
import type { Inventory } from "@/types/kata";

export default function Overview() {
  const [inventory, setInventory] = useState<Inventory | null>(null);
  const [error, setError] = useState("");
  const [digest, setDigest] = useState("");
  const [result, setResult] = useState("");

  const load = useCallback(() => {
    setError("");
    getInventory()
      .then(setInventory)
      .catch((e) => setError(getApiErrorMessage(e, "Could not read the cluster.")));
  }, []);
  useEffect(load, [load]);

  const compare = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      const res = await checkDigest(digest);
      const words = {
        listed: "Listed in the allow list.",
        "not-listed": "Not in the allow list.",
        "no-allow-list": "No allow list is configured, so nothing can match.",
      };
      setResult(`${words[res.result]} ${res.note}`);
    } catch (err) {
      setResult(getApiErrorMessage(err, "Check failed."));
    }
  };

  return (
    <EditorialPage>
      <PageHeader
        title="Overview"
        subtitle="What the Kubernetes API says about Kata Containers on this cluster."
        onRefresh={load}
      />
      <SectionCard title="RuntimeClasses">
        {error && <p role="alert">{error}</p>}
        {inventory && (
          <>
            <table className="w-full text-sm">
              <thead>
                <tr>
                  <th className={TABLE_TH_CLASS}>Name</th>
                  <th className={TABLE_TH_CLASS}>Handler</th>
                  <th className={TABLE_TH_CLASS}>Matching ready nodes</th>
                </tr>
              </thead>
              <tbody>
                {inventory.runtimeClasses.map((c) => (
                  <tr key={c.name}>
                    <td className="px-6 py-2 font-mono">{c.name}</td>
                    <td className="px-6 py-2 font-mono">{c.handler}</td>
                    <td className="px-6 py-2">
                      {c.matchingReadyNodes} of {inventory.readyNodes}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
            <ul className="mt-4 list-disc pl-5 text-sm opacity-80">
              {inventory.notes.map((n) => (
                <li key={n}>{n}</li>
              ))}
            </ul>
          </>
        )}
      </SectionCard>
      <SectionCard
        title="Launch digest comparison"
        description="Compares a value you paste with the configured allow list. It is not attestation."
      >
        <form onSubmit={compare} className="flex flex-wrap gap-3">
          <input
            aria-label="Launch digest"
            className={`${INPUT_FIELD_CLASS} flex-1 font-mono`}
            value={digest}
            onChange={(e) => setDigest(e.target.value)}
            required
          />
          <button type="submit" className="btn-secondary">
            Compare
          </button>
        </form>
        {result && <p className="mt-3 text-sm">{result}</p>}
      </SectionCard>
    </EditorialPage>
  );
}
