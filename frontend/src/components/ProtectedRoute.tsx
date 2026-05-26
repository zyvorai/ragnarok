// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Navigate, useLocation } from "react-router-dom";
import { buildLoginRedirectFrom } from "@/auth/safeRedirectPath";
import { useAuthStore } from "@/stores/auth";
import { useAuthHydrated } from "@/hooks/useAuthHydrated";
import AuthRouteFallback from "@/components/auth/AuthRouteFallback";

export default function ProtectedRoute({
  children,
}: {
  children: React.ReactNode;
}) {
  const hydrated = useAuthHydrated();
  const isAuthenticated = useAuthStore((s) => s.isAuthenticated);
  const location = useLocation();

  if (!hydrated) {
    return <AuthRouteFallback />;
  }

  if (!isAuthenticated) {
    return (
      <Navigate
        to="/login"
        state={{ from: buildLoginRedirectFrom(location), reason: "auth_required" }}
        replace
      />
    );
  }

  return <>{children}</>;
}
