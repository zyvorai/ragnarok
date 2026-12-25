// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { lazy, Suspense, type ReactNode } from "react";
import { Routes, Route } from "react-router-dom";
import Layout from "./components/Layout";
import ProtectedRoute from "./components/ProtectedRoute";
import PermissionRoute from "./components/PermissionRoute";
import { authLoginElement, authCallbackElement } from "./components/auth/AuthRoutes";
import LoadingSpinner from "./components/ui/LoadingSpinner";

const Overview = lazy(() => import("./pages/Overview"));
const Workloads = lazy(() => import("./pages/Workloads"));
const Pools = lazy(() => import("./pages/Pools"));
const Activity = lazy(() => import("./pages/Activity"));
const Settings = lazy(() => import("./pages/Settings"));
const Users = lazy(() => import("./pages/Users"));
const Roles = lazy(() => import("./pages/Roles"));
const NotFound = lazy(() => import("./pages/NotFound"));

function page(element: ReactNode) {
  return (
    <Suspense fallback={<LoadingSpinner className="text-slate-400 justify-center py-12" />}>
      <PermissionRoute>{element}</PermissionRoute>
    </Suspense>
  );
}

function App() {
  return (
    <Routes>
      <Route path="/login" element={authLoginElement} />
      <Route path="/auth/callback" element={authCallbackElement} />
      <Route
        path="/"
        element={
          <ProtectedRoute>
            <Layout />
          </ProtectedRoute>
        }
      >
        <Route index element={page(<Overview />)} />
        <Route path="workloads" element={page(<Workloads />)} />
        <Route path="pools" element={page(<Pools />)} />
        <Route path="activity" element={page(<Activity />)} />
        <Route path="settings" element={page(<Settings />)} />
        <Route path="users" element={page(<Users />)} />
        <Route path="roles" element={page(<Roles />)} />
        <Route path="*" element={page(<NotFound />)} />
      </Route>
    </Routes>
  );
}

export default App;
