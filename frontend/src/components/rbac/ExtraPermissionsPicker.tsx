// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { getPermissionMatrix } from "@/services/api";

type Props = {
  value: string;
  onChange: (csv: string) => void;
  disabled?: boolean;
};

/** Checkbox picker backed by valid_extra_permissions from the RBAC matrix API. */
export default function ExtraPermissionsPicker({ value, onChange, disabled }: Props) {
  const selected = new Set(
    value
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean),
  );
  const [options, setOptions] = useState<string[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    getPermissionMatrix()
      .then((m) => setOptions(m.valid_extra_permissions ?? []))
      .catch(() => setOptions([]))
      .finally(() => setLoading(false));
  }, []);

  const toggle = (id: string) => {
    const next = new Set(selected);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    onChange([...next].sort().join(","));
  };

  if (loading) {
    return <p className="text-xs text-slate-500">Loading permissions…</p>;
  }

  if (options.length === 0) {
    return (
      <input
        type="text"
        value={value}
        onChange={(e) => onChange(e.target.value)}
        disabled={disabled}
        placeholder="Comma-separated permission IDs"
        className="w-full bg-surface-200 border border-primary-700/20 rounded px-3 py-2 text-sm text-white"
      />
    );
  }

  return (
    <div className="grid sm:grid-cols-2 gap-2 max-h-48 overflow-y-auto p-2 border border-primary-700/20 rounded bg-surface-200/50">
      {options.map((id) => (
        <label
          key={id}
          className="flex items-center gap-2 text-xs text-slate-300 cursor-pointer"
        >
          <input
            type="checkbox"
            checked={selected.has(id)}
            disabled={disabled}
            onChange={() => toggle(id)}
            className="rounded border-primary-700/30"
          />
          <span className="font-mono text-primary-200">{id}</span>
        </label>
      ))}
    </div>
  );
}
