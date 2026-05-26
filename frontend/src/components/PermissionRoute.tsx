// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Navigate, useLocation } from "react-router-dom";
import { usePermissions } from "@/hooks/usePermissions";
import { routePermission } from "@/utils/navPermissions";
import { useToastStore } from "@/stores/toast";
import { useEffect, useRef } from "react";

export default function PermissionRoute({
  children,
  permission,
  fallback = "/",
}: {
  children: React.ReactNode;
  /** Explicit permission, or infer from current path. */
  permission?: string;
  fallback?: string;
}) {
  const location = useLocation();
  const { can } = usePermissions();
  const addToast = useToastStore((s) => s.addToast);
  const notified = useRef(false);

  const required = permission ?? routePermission(location.pathname);
  const allowed = required === null || can(required);

  useEffect(() => {
    if (!allowed && !notified.current) {
      notified.current = true;
      addToast(`You need the ${required} permission to access this page.`, "error");
    }
    if (allowed) notified.current = false;
  }, [allowed, required, addToast]);

  if (!allowed) {
    return <Navigate to={fallback} replace />;
  }

  return <>{children}</>;
}
