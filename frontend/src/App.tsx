// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { lazy, Suspense } from "react";
import { Routes, Route, Navigate } from "react-router-dom";
import Layout from "./components/Layout";
import ProtectedRoute from "./components/ProtectedRoute";
import PermissionRoute from "./components/PermissionRoute";
import { authLoginElement, authCallbackElement } from "./components/auth/AuthRoutes";
import LoadingSpinner from "./components/ui/LoadingSpinner";

// Lazy-loaded page components for code splitting
const Dashboard = lazy(() => import("./pages/Dashboard"));
const VmList = lazy(() => import("./pages/VmList"));
const VmDetail = lazy(() => import("./pages/VmDetail"));
const CreateVm = lazy(() => import("./pages/CreateVm"));
const Networks = lazy(() => import("./pages/Networks"));
const Storage = lazy(() => import("./pages/Storage"));
const Metrics = lazy(() => import("./pages/Metrics"));
const Observability = lazy(() => import("./pages/Observability"));
const Intelligence = lazy(() => import("./pages/Intelligence"));
const ConfidentialHub = lazy(() => import("./pages/ConfidentialHub"));
const FluxVmHub = lazy(() => import("./pages/FluxVmHub"));
const Platform = lazy(() => import("./pages/Platform"));
const Security = lazy(() => import("./pages/Security"));
const Incidents = lazy(() => import("./pages/Incidents"));
const Plugins = lazy(() => import("./pages/Plugins"));
const NotFound = lazy(() => import("./pages/NotFound"));
const ActivityTimeline = lazy(() => import("./pages/ActivityTimeline"));
const APIPlayground = lazy(() => import("./pages/APIPlayground"));
const Settings = lazy(() => import("./pages/Settings"));
const Users = lazy(() => import("./pages/Users"));
const Roles = lazy(() => import("./pages/Roles"));
const Ipam = lazy(() => import("./pages/Ipam"));
const DisasterRecovery = lazy(() => import("./pages/DisasterRecovery"));
const NetworkPolicies = lazy(() => import("./pages/NetworkPolicies"));
const SecurityGroups = lazy(() => import("./pages/SecurityGroups"));
function PageLoader() {
  return <LoadingSpinner className="text-slate-400 justify-center py-12" />;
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
        <Route
          index
          element={
            <Suspense fallback={<PageLoader />}>
              <Dashboard />
            </Suspense>
          }
        />
        <Route
          path="vms"
          element={
            <Suspense fallback={<PageLoader />}>
              <VmList />
            </Suspense>
          }
        />
        <Route
          path="vms/create"
          element={
            <Suspense fallback={<PageLoader />}>
              <PermissionRoute permission="vm_write">
                <CreateVm />
              </PermissionRoute>
            </Suspense>
          }
        />
        <Route
          path="vms/:id"
          element={
            <Suspense fallback={<PageLoader />}>
              <VmDetail />
            </Suspense>
          }
        />
        <Route
          path="vms/:namespace/:name"
          element={
            <Suspense fallback={<PageLoader />}>
              <VmDetail />
            </Suspense>
          }
        />
        <Route
          path="ipam"
          element={
            <Suspense fallback={<PageLoader />}>
              <Ipam />
            </Suspense>
          }
        />
        <Route
          path="networks"
          element={
            <Suspense fallback={<PageLoader />}>
              <Networks />
            </Suspense>
          }
        />
        <Route
          path="network-policies"
          element={
            <Suspense fallback={<PageLoader />}>
              <NetworkPolicies />
            </Suspense>
          }
        />
        <Route
          path="security-groups"
          element={
            <Suspense fallback={<PageLoader />}>
              <SecurityGroups />
            </Suspense>
          }
        />
        <Route
          path="disaster-recovery"
          element={
            <Suspense fallback={<PageLoader />}>
              <PermissionRoute permission="backup_read">
                <DisasterRecovery />
              </PermissionRoute>
            </Suspense>
          }
        />
        <Route
          path="storage"
          element={
            <Suspense fallback={<PageLoader />}>
              <Storage />
            </Suspense>
          }
        />
        <Route
          path="metrics"
          element={
            <Suspense fallback={<PageLoader />}>
              <Metrics />
            </Suspense>
          }
        />
        <Route
          path="observability"
          element={
            <Suspense fallback={<PageLoader />}>
              <Observability />
            </Suspense>
          }
        />
        <Route
          path="ai"
          element={
            <Suspense fallback={<PageLoader />}>
              <Navigate to="/intelligence" replace />
            </Suspense>
          }
        />
        <Route
          path="intelligence"
          element={
            <Suspense fallback={<PageLoader />}>
              <PermissionRoute permission="ai_run">
                <Intelligence />
              </PermissionRoute>
            </Suspense>
          }
        />
        <Route
          path="confidential"
          element={
            <Suspense fallback={<PageLoader />}>
              <PermissionRoute permission="vm_read">
                <ConfidentialHub />
              </PermissionRoute>
            </Suspense>
          }
        />
        <Route
          path="fluxvm"
          element={
            <Suspense fallback={<PageLoader />}>
              <PermissionRoute permission="vm_read">
                <FluxVmHub />
              </PermissionRoute>
            </Suspense>
          }
        />
        <Route path="platform" element={<Navigate to="/platform/templates" replace />} />
        <Route
          path="platform/:section"
          element={
            <Suspense fallback={<PageLoader />}>
              <PermissionRoute>
                <Platform />
              </PermissionRoute>
            </Suspense>
          }
        />
        <Route
          path="security"
          element={
            <Suspense fallback={<PageLoader />}>
              <PermissionRoute permission="audit_read">
                <Security />
              </PermissionRoute>
            </Suspense>
          }
        />
        <Route
          path="incidents"
          element={
            <Suspense fallback={<PageLoader />}>
              <PermissionRoute permission="audit_read">
                <Incidents />
              </PermissionRoute>
            </Suspense>
          }
        />
        <Route
          path="plugins"
          element={
            <Suspense fallback={<PageLoader />}>
              <PermissionRoute>
                <Plugins />
              </PermissionRoute>
            </Suspense>
          }
        />
        <Route
          path="activity"
          element={
            <Suspense fallback={<PageLoader />}>
              <PermissionRoute permission="audit_read">
                <ActivityTimeline />
              </PermissionRoute>
            </Suspense>
          }
        />
        <Route
          path="api-playground"
          element={
            <Suspense fallback={<PageLoader />}>
              <PermissionRoute>
                <APIPlayground />
              </PermissionRoute>
            </Suspense>
          }
        />
        <Route
          path="settings"
          element={
            <Suspense fallback={<PageLoader />}>
              <Settings />
            </Suspense>
          }
        />
        <Route
          path="users"
          element={
            <Suspense fallback={<PageLoader />}>
              <PermissionRoute permission="user_manage">
                <Users />
              </PermissionRoute>
            </Suspense>
          }
        />
        <Route
          path="roles"
          element={
            <Suspense fallback={<PageLoader />}>
              <PermissionRoute permission="user_manage">
                <Roles />
              </PermissionRoute>
            </Suspense>
          }
        />
        <Route
          path="*"
          element={
            <Suspense fallback={<PageLoader />}>
              <NotFound />
            </Suspense>
          }
        />
      </Route>
    </Routes>
  );
}

export default App;
