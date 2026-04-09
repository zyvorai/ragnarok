import { Outlet, Link, useLocation, useNavigate } from "react-router-dom";
import {
  Server,
  Network,
  HardDrive,
  BarChart3,
  Plus,
  Brain,
  LogOut,
  User,
  LayoutDashboard,
  Shield,
  ShieldCheck,
  AlertTriangle,
  Puzzle,
} from "lucide-react";
import { useAuthStore } from "@/stores/auth";
import IncidentBanner from "@/components/IncidentBanner";

const navigation = [
  { name: "Dashboard", href: "/", icon: LayoutDashboard },
  { name: "Virtual Machines", href: "/vms", icon: Server },
  { name: "AI Intelligence", href: "/ai", icon: Brain },
  { name: "Networks", href: "/networks", icon: Network },
  { name: "Storage", href: "/storage", icon: HardDrive },
  { name: "Metrics", href: "/metrics", icon: BarChart3 },
  { name: "Security", href: "/security", icon: ShieldCheck },
  { name: "Incidents", href: "/incidents", icon: AlertTriangle },
  { name: "Extensions", href: "/plugins", icon: Puzzle },
] as const;

export default function Layout() {
  const location = useLocation();
  const navigate = useNavigate();
  const user = useAuthStore((s) => s.user);
  const logout = useAuthStore((s) => s.logout);

  const isActive = (href: string) => {
    if (href === "/") return location.pathname === "/";
    return location.pathname.startsWith(href);
  };

  const handleLogout = () => {
    logout();
    navigate("/login");
  };

  return (
    <div className="min-h-screen bg-surface-300">
      {/* Header with gradient */}
      <header className="relative bg-surface-100 border-b border-primary-700/30 overflow-hidden">
        {/* Subtle gradient overlay */}
        <div className="absolute inset-0 bg-gradient-to-r from-primary-900/20 via-transparent to-primary-900/10 pointer-events-none" />
        <div className="relative mx-auto px-4 sm:px-6 lg:px-8">
          <div className="flex h-14 items-center justify-between">
            <div className="flex items-center gap-3">
              <Link to="/" className="flex items-center gap-2 group">
                <div className="w-8 h-8 rounded-lg bg-gradient-to-br from-primary-400 to-primary-700 flex items-center justify-center shadow-lg shadow-primary-500/20 group-hover:shadow-primary-500/40 transition-shadow">
                  <Server className="h-4 w-4 text-white" />
                </div>
                <h1 className="text-lg font-bold text-gradient tracking-tight">KubeVM Studio</h1>
              </Link>
              <span className="text-[10px] text-primary-400/50 font-mono px-1.5 py-0.5 rounded bg-primary-700/10 border border-primary-700/20">v0.2.0</span>
            </div>
            <div className="flex items-center gap-3">
              <Link
                to="/vms/create"
                className="flex items-center gap-2 px-3 py-1.5 bg-gradient-to-r from-primary-500 to-primary-600 text-white text-sm rounded-md hover:from-primary-400 hover:to-primary-500 transition-all shadow-md shadow-primary-500/20 hover:shadow-primary-500/30 font-medium"
              >
                <Plus className="h-3.5 w-3.5" />
                Create VM
              </Link>

              {user && (
                <div className="flex items-center gap-2 ml-1 pl-3 border-l border-primary-700/20">
                  <div className="flex items-center gap-1.5">
                    <div className="w-6 h-6 rounded-full bg-gradient-to-br from-primary-600 to-primary-800 flex items-center justify-center ring-1 ring-primary-500/20">
                      <User className="h-3 w-3 text-primary-200" />
                    </div>
                    <span className="text-sm text-slate-300">{user.username}</span>
                    <span className="flex items-center gap-0.5 text-[10px] px-1.5 py-0.5 rounded bg-primary-700/30 text-primary-300 font-medium uppercase tracking-wider border border-primary-600/20">
                      <Shield className="h-2.5 w-2.5" />
                      {user.role}
                    </span>
                  </div>
                  <button
                    onClick={handleLogout}
                    className="p-1.5 text-slate-500 hover:text-primary-400 hover:bg-surface-50 rounded transition-colors"
                    aria-label="Sign out"
                  >
                    <LogOut className="h-3.5 w-3.5" />
                  </button>
                </div>
              )}
            </div>
          </div>
        </div>
      </header>

      <IncidentBanner />

      <div className="flex">
        {/* Sidebar with gradient background */}
        <aside className="w-56 bg-surface-200 border-r border-primary-700/20 min-h-[calc(100vh-3.5rem)] relative">
          {/* Subtle top gradient */}
          <div className="absolute top-0 left-0 right-0 h-24 bg-gradient-to-b from-primary-900/10 to-transparent pointer-events-none" />
          <nav className="relative p-3 space-y-0.5">
            {navigation.map((item) => {
              const Icon = item.icon;
              const active = isActive(item.href);
              return (
                <Link
                  key={item.name}
                  to={item.href}
                  className={`flex items-center gap-2.5 px-3 py-2 rounded-md text-sm transition-all relative ${
                    active
                      ? "bg-primary-500/15 text-primary-400 font-medium nav-active"
                      : "text-slate-400 hover:bg-surface-50 hover:text-slate-200"
                  }`}
                >
                  <Icon className={`h-4 w-4 ${active ? "text-primary-400" : ""}`} />
                  {item.name}
                  {active && (
                    <div className="absolute right-2 w-1.5 h-1.5 rounded-full bg-primary-400 animate-pulse-glow" />
                  )}
                </Link>
              );
            })}
          </nav>

          {/* Sidebar footer */}
          <div className="absolute bottom-0 w-56 p-3 border-t border-primary-700/20">
            <div className="flex items-center gap-2 text-[10px] text-slate-600 uppercase tracking-widest font-mono">
              <div className="w-2 h-2 rounded-full bg-success animate-glow-pulse" />
              Cluster Connected
            </div>
          </div>
        </aside>

        {/* Main content */}
        <main className="flex-1 p-6 overflow-auto animate-fade-in">
          <Outlet />
        </main>
      </div>
    </div>
  );
}
