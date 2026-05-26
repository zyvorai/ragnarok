// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useState } from "react";
import { listCustomRoles, type CustomRoleRecord } from "@/services/api";

type Props = {
  value: string;
  onChange: (roleId: string) => void;
};

/** Optional custom role template assignable on user create/edit. */
export default function CustomRoleSelect({ value, onChange }: Props) {
  const [roles, setRoles] = useState<CustomRoleRecord[]>([]);

  useEffect(() => {
    listCustomRoles()
      .then(setRoles)
      .catch(() => setRoles([]));
  }, []);

  return (
    <select
      value={value}
      onChange={(e) => onChange(e.target.value)}
      className="w-full bg-surface-200 border border-primary-700/20 rounded px-3 py-2 text-sm text-white"
    >
      <option value="">No custom role</option>
      {roles.map((r) => (
        <option key={r.id} value={r.id}>
          {r.name}
        </option>
      ))}
    </select>
  );
}
