// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef, type ReactNode } from "react";
import { Navigate, useLocation } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { useAuthStore } from "@/stores/auth";
import { useAuthHydrated } from "@/hooks/useAuthHydrated";
import { safeRedirectPath } from "@/auth/safeRedirectPath";
import { useToastStore } from "@/stores/toast";
import AuthRouteFallback from "@/components/auth/AuthRouteFallback";

type GuestLocationState = {
  from?: string;
};

export default function GuestRoute({ children }: { children: ReactNode }) {
  const { t } = useTranslation();
  const hydrated = useAuthHydrated();
  const isAuthenticated = useAuthStore((s) => s.isAuthenticated);
  const location = useLocation();
  const addToast = useToastStore((s) => s.addToast);
  const toastedRef = useRef(false);
  const wasHydratedRef = useRef(false);

  useEffect(() => {
    // Only toast when hydration *just* completed and the restored session was
    // already authenticated -- i.e. the user navigated here with an existing
    // session. A live login (submitted while already mounted here, hydrated
    // long ago) flips isAuthenticated without a hydration transition, so it's
    // excluded -- the login form already shows its own "Welcome back" toast.
    const justHydrated = hydrated && !wasHydratedRef.current;
    wasHydratedRef.current = hydrated;
    if (!justHydrated || !isAuthenticated || toastedRef.current) return;
    toastedRef.current = true;
    addToast(t("login.alreadySignedIn"), "info");
  }, [hydrated, isAuthenticated, addToast, t]);

  if (!hydrated) {
    return <AuthRouteFallback />;
  }

  if (isAuthenticated) {
    const state = location.state as GuestLocationState | null;
    const target = safeRedirectPath(state?.from, "/");
    return <Navigate to={target} replace />;
  }

  return <>{children}</>;
}
