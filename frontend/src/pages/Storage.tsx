// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect, useCallback } from "react";
import { HardDrive, Plus } from "lucide-react";
import PageHeader from "@/components/PageHeader";
import LoadingSpinner from "@/components/ui/LoadingSpinner";
import {
  CARD_SURFACE_CLASS,
  INPUT_FIELD_CLASS,
  TABLE_CONTAINER_CLASS,
  TABLE_TH_CLASS,
} from "@/utils/formClasses";
import { getVolumes, createVolume, getStorageClassRecommendations } from "@/services/api";
import ErrorAlert from "@/components/ui/ErrorAlert";
import { usePolling } from "@/hooks/usePolling";
import type { Volume } from "@/types";

export default function Storage() {
  const [volumes, setVolumes] = useState<Volume[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [showCreate, setShowCreate] = useState(false);
  const [newVolume, setNewVolume] = useState({
    name: "",
    size: "10Gi",
    storage_class: "standard",
  });
  const [classRecs, setClassRecs] = useState<
    Array<{ name: string; recommendation: string; is_default: boolean }>
  >([]);

  const fetchVolumes = useCallback(async () => {
    try {
      setError(null);
      const data = await getVolumes({ per_page: 200 });
      setVolumes(data.items);
    } catch {
      setError("Failed to load storage volumes");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    fetchVolumes();
    getStorageClassRecommendations()
      .then(setClassRecs)
      .catch(() => setClassRecs([]));
  }, [fetchVolumes]);

  usePolling(fetchVolumes, 15000);

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newVolume.name.trim()) return;
    setError(null);
    try {
      await createVolume(newVolume);
      setShowCreate(false);
      setNewVolume({ name: "", size: "10Gi", storage_class: "standard" });
      await fetchVolumes();
    } catch {
      setError("Failed to create volume");
    }
  };

  if (loading) {
    return <LoadingSpinner message="Loading storage..." />;
  }

  return (
    <div>
      <PageHeader
        title="Storage"
        subtitle="Persistent volumes and storage class recommendations"
        icon={<HardDrive className="h-7 w-7 text-primary-400" />}
        onRefresh={fetchVolumes}
        refreshing={loading}
        actions={
          <button
            type="button"
            onClick={() => setShowCreate(!showCreate)}
            className="btn-primary"
          >
            <Plus className="h-4 w-4" />
            Create Volume
          </button>
        }
      />

      {error && <ErrorAlert message={error} />}

      {classRecs.length > 0 && (
        <div className={`mb-6 p-4 ${CARD_SURFACE_CLASS}`}>
          <h3 className="text-sm font-semibold text-white mb-2">Storage class recommendations</h3>
          <ul className="text-xs text-slate-400 space-y-1">
            {classRecs.map((c) => (
              <li key={c.name}>
                <span className="font-mono text-primary-300">{c.name}</span>
                {c.is_default ? " (default)" : ""} — {c.recommendation}
              </li>
            ))}
          </ul>
        </div>
      )}

      {showCreate && (
        <div className={`${CARD_SURFACE_CLASS} p-6 mb-6`}>
          <h3 className="text-lg font-semibold text-white mb-4">
            Create Volume
          </h3>
          <form onSubmit={handleCreate} className="space-y-4">
            <div>
              <label htmlFor="vol-name" className="block text-sm font-medium text-slate-300 mb-1">
                Name
              </label>
              <input
                id="vol-name"
                type="text"
                value={newVolume.name}
                onChange={(e) =>
                  setNewVolume({ ...newVolume, name: e.target.value })
                }
                className={INPUT_FIELD_CLASS}
                placeholder="my-volume"
                required
              />
            </div>
            <div className="grid grid-cols-2 gap-4">
              <div>
                <label htmlFor="vol-size" className="block text-sm font-medium text-slate-300 mb-1">
                  Size
                </label>
                <select
                  id="vol-size"
                  value={newVolume.size}
                  onChange={(e) =>
                    setNewVolume({ ...newVolume, size: e.target.value })
                  }
                  className={INPUT_FIELD_CLASS}
                >
                  <option value="1Gi">1 GB</option>
                  <option value="5Gi">5 GB</option>
                  <option value="10Gi">10 GB</option>
                  <option value="20Gi">20 GB</option>
                  <option value="50Gi">50 GB</option>
                  <option value="100Gi">100 GB</option>
                </select>
              </div>
              <div>
                <label htmlFor="vol-class" className="block text-sm font-medium text-slate-300 mb-1">
                  Storage Class
                </label>
                <select
                  id="vol-class"
                  value={newVolume.storage_class}
                  onChange={(e) =>
                    setNewVolume({
                      ...newVolume,
                      storage_class: e.target.value,
                    })
                  }
                  className={INPUT_FIELD_CLASS}
                >
                  <option value="standard">Standard</option>
                  <option value="fast">Fast (SSD)</option>
                  <option value="local-path">Local Path</option>
                </select>
              </div>
            </div>
            <div className="flex gap-3">
              <button
                type="submit"
                className="px-4 py-2 bg-primary-500 text-white rounded-lg hover:bg-primary-600 transition-colors"
              >
                Create
              </button>
              <button
                type="button"
                onClick={() => setShowCreate(false)}
                className="btn-secondary"
              >
                Cancel
              </button>
            </div>
          </form>
        </div>
      )}

      {volumes.length === 0 ? (
        <div className={`${CARD_SURFACE_CLASS} p-12 text-center`}>
          <p className="text-slate-400 text-lg mb-4">
            No storage volumes found
          </p>
          <button
            onClick={() => setShowCreate(true)}
            className="px-4 py-2 bg-primary-500 text-white rounded-lg hover:bg-primary-600 transition-colors"
          >
            Create your first volume
          </button>
        </div>
      ) : (
        <div className={TABLE_CONTAINER_CLASS}>
          <table className="w-full">
            <thead>
              <tr className="border-b border-slate-700/50">
                <th scope="col" className={TABLE_TH_CLASS}>
                  Name
                </th>
                <th scope="col" className={TABLE_TH_CLASS}>
                  Size
                </th>
                <th scope="col" className={TABLE_TH_CLASS}>
                  Storage Class
                </th>
                <th scope="col" className={TABLE_TH_CLASS}>
                  Namespace
                </th>
                <th scope="col" className={TABLE_TH_CLASS}>
                  Status
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-primary-700/20">
              {volumes.map((vol) => (
                <tr
                  key={`${vol.namespace}/${vol.name}`}
                  className="table-row-hover transition-colors"
                >
                  <td className="px-6 py-4 text-white font-medium">
                    {vol.name}
                  </td>
                  <td className="px-6 py-4 text-slate-300">{vol.size}</td>
                  <td className="px-6 py-4 text-slate-300">
                    {vol.storage_class}
                  </td>
                  <td className="px-6 py-4 text-slate-300">{vol.namespace}</td>
                  <td className="px-6 py-4 text-slate-300">
                    {vol.attached_to || "Available"}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
