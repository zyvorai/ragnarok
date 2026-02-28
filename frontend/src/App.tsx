import { Routes, Route } from "react-router-dom";
import Layout from "./components/Layout";
import ProtectedRoute from "./components/ProtectedRoute";
import Login from "./pages/Login";
import Dashboard from "./pages/Dashboard";
import VmList from "./pages/VmList";
import VmDetail from "./pages/VmDetail";
import CreateVm from "./pages/CreateVm";
import Networks from "./pages/Networks";
import Storage from "./pages/Storage";
import Metrics from "./pages/Metrics";
import AiDashboard from "./pages/AiDashboard";
import NotFound from "./pages/NotFound";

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
        <Route index element={<Dashboard />} />
        <Route path="vms" element={<VmList />} />
        <Route path="vms/:id" element={<VmDetail />} />
        <Route path="vms/create" element={<CreateVm />} />
        <Route path="networks" element={<Networks />} />
        <Route path="storage" element={<Storage />} />
        <Route path="metrics" element={<Metrics />} />
        <Route path="ai" element={<AiDashboard />} />
        <Route path="*" element={<NotFound />} />
      </Route>
    </Routes>
  );
}

export default App;
