// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useAuthStore } from "@/stores/auth";
import { isAdminRole } from "@/utils/roles";

/** Shows namespace scope when the user is restricted to specific namespaces. */
export default function NamespaceScopeBanner() {
  const role = useAuthStore((s) => s.user?.role);
  const allowed = useAuthStore((s) => s.allowedNamespaces);

  if (isAdminRole(role) || allowed.length === 0) {
    return null;
  }

  return (
    <div
      className="mb-4 px-3 py-2 rounded-lg border border-primary-600/30 bg-primary-500/10 text-sm text-primary-200"
      role="status"
    >
      <span className="font-medium">Namespace scope:</span>{" "}
      <span className="font-mono text-primary-100">{allowed.join(", ")}</span>
    </div>
  );
}
