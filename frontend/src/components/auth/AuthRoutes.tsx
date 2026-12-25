// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

/* eslint-disable react-refresh/only-export-components -- this module exports route elements */
import { lazy, Suspense, type ReactNode } from "react";
import Login from "@/pages/Login";
import GuestRoute from "@/components/auth/GuestRoute";
import AuthRouteFallback from "@/components/auth/AuthRouteFallback";
import AuthErrorBoundary from "@/components/auth/AuthErrorBoundary";

const OidcCallback = lazy(() => import("@/pages/OidcCallback"));

function AuthRouteShell({ children }: { children: ReactNode }) {
  return <AuthErrorBoundary>{children}</AuthErrorBoundary>;
}

export const authLoginElement = (
  <AuthRouteShell>
    <GuestRoute>
      <Login />
    </GuestRoute>
  </AuthRouteShell>
);

export const authCallbackElement = (
  <AuthRouteShell>
    <Suspense fallback={<AuthRouteFallback />}>
      <OidcCallback />
    </Suspense>
  </AuthRouteShell>
);
