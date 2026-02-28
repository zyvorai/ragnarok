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
} from "lucide-react";
import { useAuthStore } from "@/stores/auth";

export default function Layout() {
  const location = useLocation();
  const navigate = useNavigate();
  const user = useAuthStore((s) => s.user);
  const logout = useAuthStore((s) => s.logout);

  const navigation = [
    { name: "Dashboard", href: "/", icon: BarChart3 },
    { name: "Virtual Machines", href: "/vms", icon: Server },
    { name: "AI Intelligence", href: "/ai", icon: Brain },
    { name: "Networks", href: "/networks", icon: Network },
    { name: "Storage", href: "/storage", icon: HardDrive },
    { name: "Metrics", href: "/metrics", icon: BarChart3 },
  ];

  const isActive = (href: string) => {
    if (href === "/") return location.pathname === "/";
    return location.pathname.startsWith(href);
  };

  const handleLogout = () => {
    logout();
    navigate("/login");
  };

  return (
    <div className="min-h-screen bg-slate-900">
      {/* Header */}
      <header className="bg-slate-800 border-b border-slate-700">
        <div className="mx-auto px-4 sm:px-6 lg:px-8">
          <div className="flex h-16 items-center justify-between">
            <div className="flex items-center">
              <h1 className="text-2xl font-bold text-white">KubeVM Studio</h1>
              <span className="ml-3 text-sm text-slate-400">
                v0.2.0 AI-Enhanced
              </span>
            </div>
            <div className="flex items-center gap-4">
              <Link
                to="/vms/create"
                className="flex items-center gap-2 px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 transition-colors"
              >
                <Plus className="h-4 w-4" />
                Create VM
              </Link>

              {user && (
                <div className="flex items-center gap-3 ml-2 pl-4 border-l border-slate-700">
                  <div className="flex items-center gap-2 text-slate-300">
                    <User className="h-4 w-4" />
                    <span className="text-sm">{user.username}</span>
                    <span className="text-xs text-slate-500 capitalize">
                      ({user.role})
                    </span>
                  </div>
                  <button
                    onClick={handleLogout}
                    className="p-2 text-slate-400 hover:text-white hover:bg-slate-700 rounded transition-colors"
                    aria-label="Sign out"
                  >
                    <LogOut className="h-4 w-4" />
                  </button>
                </div>
              )}
            </div>
          </div>
        </div>
      </header>

      <div className="flex">
        {/* Sidebar */}
        <aside className="w-64 bg-slate-800 border-r border-slate-700 min-h-[calc(100vh-4rem)]">
          <nav className="p-4 space-y-2">
            {navigation.map((item) => {
              const Icon = item.icon;
              return (
                <Link
                  key={item.name}
                  to={item.href}
                  className={`flex items-center gap-3 px-4 py-3 rounded-lg transition-colors ${
                    isActive(item.href)
                      ? "bg-primary-600 text-white"
                      : "text-slate-300 hover:bg-slate-700 hover:text-white"
                  }`}
                >
                  <Icon className="h-5 w-5" />
                  {item.name}
                </Link>
              );
            })}
          </nav>
        </aside>

        {/* Main content */}
        <main className="flex-1 p-8">
          <Outlet />
        </main>
      </div>
    </div>
  );
}
