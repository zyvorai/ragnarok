import { lazy, Suspense } from "react";
import { Routes, Route } from "react-router-dom";
import Layout from "./components/Layout";
import ProtectedRoute from "./components/ProtectedRoute";
import Login from "./pages/Login";
import { RefreshCw } from "lucide-react";

// Lazy-loaded page components for code splitting
const Dashboard = lazy(() => import("./pages/Dashboard"));
const VmList = lazy(() => import("./pages/VmList"));
const VmDetail = lazy(() => import("./pages/VmDetail"));
const CreateVm = lazy(() => import("./pages/CreateVm"));
const Networks = lazy(() => import("./pages/Networks"));
const Storage = lazy(() => import("./pages/Storage"));
const Metrics = lazy(() => import("./pages/Metrics"));
const AiDashboard = lazy(() => import("./pages/AiDashboard"));
const NotFound = lazy(() => import("./pages/NotFound"));

function PageLoader() {
  return (
    <div className="flex items-center gap-2 text-slate-400 justify-center py-12">
      <RefreshCw className="h-5 w-5 animate-spin" />
      Loading...
    </div>
  );
}

function App() {
  return (
    <Routes>
      <Route path="/login" element={<Login />} />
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
              <CreateVm />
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
          path="networks"
          element={
            <Suspense fallback={<PageLoader />}>
              <Networks />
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
          path="ai"
          element={
            <Suspense fallback={<PageLoader />}>
              <AiDashboard />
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
