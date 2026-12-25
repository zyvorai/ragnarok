// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { listNamespaces } from "@/services/api";

type Props = {
  value: string;
  onChange: (csv: string) => void;
  disabled?: boolean;
};

/** Multi-select for allowed namespaces (admins: cluster list; scoped users: fixed grants). */
export default function NamespaceMultiSelect({ value, onChange, disabled }: Props) {
  const selected = new Set(
    value
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean),
  );
  const [options, setOptions] = useState<string[]>([]);
  const [scoped, setScoped] = useState(false);

  useEffect(() => {
    listNamespaces()
      .then((r) => {
        setOptions(r.items.map((i) => i.name));
        setScoped(r.scoped);
        if (r.scoped && r.items.length > 0 && !value.trim()) {
          onChange(r.items.map((i) => i.name).join(","));
        }
      })
      .catch(() => setOptions([]));
    // Mount-once fetch; `onChange`/`value` are read only to seed an initial default and
    // aren't memoized by callers, so including them would re-fetch on every parent render.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const toggle = (ns: string) => {
    const next = new Set(selected);
    if (next.has(ns)) next.delete(ns);
    else next.add(ns);
    onChange([...next].sort().join(","));
  };

  if (options.length === 0) {
    return (
      <input
        type="text"
        value={value}
        disabled={disabled}
        onChange={(e) => onChange(e.target.value)}
        placeholder="Comma-separated namespaces"
        className="w-full input-field text-sm"
      />
    );
  }

  return (
    <div className="space-y-1">
      {scoped && (
        <p className="text-xs text-slate-500">Your account is limited to these namespaces.</p>
      )}
      <div className="grid sm:grid-cols-2 gap-1 max-h-32 overflow-y-auto p-2 border border-primary-700/20 rounded-sm">
        {options.map((ns) => (
          <label key={ns} className="flex items-center gap-2 text-xs text-slate-300">
            <input
              type="checkbox"
              checked={selected.has(ns)}
              disabled={disabled || scoped}
              onChange={() => toggle(ns)}
            />
            <span className="font-mono">{ns}</span>
          </label>
        ))}
      </div>
    </div>
  );
}
