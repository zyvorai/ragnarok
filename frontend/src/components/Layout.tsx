// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useCallback, useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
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
  ChevronDown,
  X,
  Menu,
  Boxes,
  Settings as SettingsIcon,
  Activity,
  Camera,
  GitBranch,
  Cloud,
  Radar,
  Lock,
  Sparkles,
} from "lucide-react";
import CommandPalette from "@/components/CommandPalette";
import ConnectionStatus from "@/components/ConnectionStatus";
import HelpMenu from "@/components/HelpMenu";
import AboutDialog from "@/components/AboutDialog";
import KeyboardShortcuts from "@/components/KeyboardShortcuts";
import Breadcrumb from "@/components/Breadcrumb";
import NavLink, {
  createVmButtonClass,
  navDropdownPanelClass,
  navGroupButtonClass,
} from "@/components/NavLink";
import { ZyvorFooter } from "@/components/ZyvorBrand";
import { performLogout } from "@/auth/session";
import { useAuthStore } from "@/stores/auth";
import { usePermissions } from "@/hooks/usePermissions";
import { navItemAllowed } from "@/utils/navPermissions";
import NamespaceScopeBanner from "@/components/NamespaceScopeBanner";
import { useClusterStore } from "@/stores/cluster";
import { getClusters, getMyPermissions } from "@/services/api";
import type { ClusterInfo } from "@/types";
import { useVmStore } from "@/stores/vm";
import ThemePicker from "@/components/ThemePicker";
import { useThemeStore } from "@/stores/theme";
import { useToastStore } from "@/stores/toast";
import { useSSE } from "@/hooks/useSSE";
import IncidentBanner from "@/components/IncidentBanner";
import SessionExpiryBanner from "@/components/auth/SessionExpiryBanner";
import SessionFocusRefresh from "@/components/auth/SessionFocusRefresh";
import type { VmStatus, SseEvent } from "@/types";

const navGroups = [
  {
    label: "Overview",
    items: [
      { name: "Dashboard", href: "/", icon: LayoutDashboard, i18nKey: "nav.dashboard" },
      { name: "Metrics", href: "/metrics", icon: BarChart3, i18nKey: "nav.metrics" },
      { name: "Observability", href: "/observability", icon: Radar, i18nKey: "nav.observability" },
      { name: "Incidents", href: "/incidents", icon: AlertTriangle, i18nKey: "nav.incidents" },
    ],
  },
  {
    label: "Infrastructure",
    items: [
      { name: "Virtual Machines", href: "/vms", icon: Server, i18nKey: "nav.vms" },
      { name: "Templates", href: "/platform/templates", icon: Boxes, i18nKey: "nav.templates" },
      { name: "Clusters", href: "/platform/clusters", icon: Cloud, i18nKey: "nav.clusters" },
      { name: "Backups", href: "/platform/backups", icon: Camera, i18nKey: "nav.backups" },
      { name: "DR Wizard", href: "/disaster-recovery", icon: Camera, i18nKey: "nav.dr" },
      { name: "GitOps", href: "/platform/gitops", icon: GitBranch, i18nKey: "nav.gitops" },
      { name: "Networks", href: "/networks", icon: Network, i18nKey: "nav.networks" },
      { name: "Net policies", href: "/network-policies", icon: ShieldCheck, i18nKey: "nav.netpol" },
      { name: "IPAM", href: "/ipam", icon: Network, i18nKey: "nav.ipam" },
      { name: "Storage", href: "/storage", icon: HardDrive, i18nKey: "nav.storage" },
    ],
  },
  {
    label: "Intelligence",
    items: [
      { name: "Intelligence", href: "/intelligence", icon: Brain, i18nKey: "nav.ai" },
      { name: "Confidential", href: "/confidential", icon: Lock, i18nKey: "nav.confidential" },
      { name: "Security", href: "/security", icon: ShieldCheck, i18nKey: "nav.security" },
      { name: "Extensions", href: "/plugins", icon: Puzzle, i18nKey: "nav.plugins" },
    ],
  },
  {
    label: "Tools",
    items: [
      { name: "Activity", href: "/activity", icon: Activity, i18nKey: "nav.activity" },
      { name: "API Playground", href: "/api-playground", icon: Shield },
      { name: "Settings", href: "/settings", icon: SettingsIcon, i18nKey: "nav.settings" },
      { name: "Users", href: "/users", icon: User, i18nKey: "nav.users" },
      { name: "Roles", href: "/roles", icon: Shield, i18nKey: "nav.roles" },
    ],
  },
] as const;

export default function Layout() {
  const { t } = useTranslation();
  const location = useLocation();
  const navigate = useNavigate();
  const user = useAuthStore((s) => s.user);
  const isAuthenticated = useAuthStore((s) => s.isAuthenticated);
  const { can, canWriteVm } = usePermissions();
  const setPermissions = useAuthStore((s) => s.setPermissions);
  const setAllowedNamespaces = useAuthStore((s) => s.setAllowedNamespaces);
  const addToast = useToastStore((s) => s.addToast);
  const [openDropdown, setOpenDropdown] = useState<string | null>(null);
  const dropdownCloseTimer = useRef<ReturnType<typeof setTimeout> | null>(null);

  const cancelDropdownClose = useCallback(() => {
    if (dropdownCloseTimer.current) {
      clearTimeout(dropdownCloseTimer.current);
      dropdownCloseTimer.current = null;
    }
  }, []);

  const scheduleDropdownClose = useCallback(() => {
    cancelDropdownClose();
    dropdownCloseTimer.current = setTimeout(() => setOpenDropdown(null), 300);
  }, [cancelDropdownClose]);

  const openNavDropdown = useCallback(
    (label: string) => {
      cancelDropdownClose();
      setOpenDropdown(label);
    },
    [cancelDropdownClose],
  );

  useEffect(() => () => cancelDropdownClose(), [cancelDropdownClose]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "?" || e.metaKey || e.ctrlKey || e.altKey) return;
      const tag = (e.target as HTMLElement)?.tagName;
      if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return;
      e.preventDefault();
      setShortcutsOpen(true);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);
  const [shortcutsOpen, setShortcutsOpen] = useState(false);
  const [aboutOpen, setAboutOpen] = useState(false);
  const [clusters, setClusters] = useState<ClusterInfo[]>([]);
  const theme = useThemeStore((s) => s.theme);
  const cycleTheme = useThemeStore((s) => s.cycleTheme);
  const steel = theme === "steel";
  const aurora = theme === "aurora";
  const selectedClusterId = useClusterStore((s) => s.selectedClusterId);
  const setSelectedClusterId = useClusterStore((s) => s.setSelectedClusterId);

  useEffect(() => {
    getClusters()
      .then(setClusters)
      .catch(() => setClusters([]));
  }, []);

  useEffect(() => {
    if (!isAuthenticated) return;
    getMyPermissions()
      .then((r) => {
        setPermissions(r.permissions.map(String));
        setAllowedNamespaces(r.allowed_namespaces ?? []);
      })
      .catch(() => {
        setPermissions([]);
        setAllowedNamespaces([]);
      });
  }, [isAuthenticated, setPermissions, setAllowedNamespaces]);

  const handleSseEvent = useCallback(
    (event: SseEvent) => {
      switch (event.type) {
        case "VmStateChanged":
          useVmStore.getState().mergeVmUpdate(event.vm_name, event.new_status as VmStatus);
          break;
        case "IncidentDetected":
          addToast(`Incident: ${event.title}`, "error");
          break;
        default:
          break;
      }
    },
    [addToast],
  );
  useSSE(handleSseEvent);

  const isActive = (href: string) => {
    if (href === "/") return location.pathname === "/";
    if (href.startsWith("/platform/")) return location.pathname === href;
    return location.pathname.startsWith(href);
  };

  const isGroupActive = (group: (typeof navGroups)[number]) =>
    group.items.some((item) => isActive(item.href));

  const handleLogout = () => {
    performLogout();
    navigate("/login", { state: { reason: "signed_out" }, replace: true });
  };

  const shellClass =
    steel ? "dashboard-steel" : aurora ? "dashboard-aurora" : "";
  const contentClass = steel ? "steel-content" : aurora ? "aurora-content" : "";
  const headerBorder = steel
    ? "border-[rgba(140,160,190,0.18)]"
    : aurora
      ? "border-[rgba(167,139,250,0.15)]"
      : "border-primary-700/30";

  return (
    <div className={`h-screen flex flex-col shell-canvas ${shellClass}`}>
      {/* Top Navbar */}
      <header
        id="app-topnav"
        className={`sticky top-0 z-50 shell-header border-b ${headerBorder} flex-shrink-0`}
      >
        <div className="app-shell flex items-center h-14">
          {/* Left: Logo */}
          <Link to="/" className="flex items-center gap-2 mr-8 shrink-0 group">
            <div className="w-8 h-8 rounded-lg bg-gradient-to-br from-primary-400 to-primary-700 flex items-center justify-center shadow-lg shadow-primary-500/20 group-hover:shadow-primary-500/40 transition-shadow">
              <Server className="h-4 w-4 text-white" />
            </div>
            <h1 className="text-xl font-bold text-gradient">Ragnarok</h1>
          </Link>

          {/* Desktop Navigation Groups */}
          <nav className="hidden md:flex items-center gap-1 flex-1">
            {navGroups.map((group) => (
              <div
                key={group.label}
                className="relative"
                onMouseEnter={() => openNavDropdown(group.label)}
                onMouseLeave={scheduleDropdownClose}
              >
                <button
                  type="button"
                  onClick={() =>
                    setOpenDropdown(openDropdown === group.label ? null : group.label)
                  }
                  className={navGroupButtonClass(isGroupActive(group), theme)}
                >
                  {group.label}
                  <ChevronDown className="h-3.5 w-3.5" />
                </button>

                {openDropdown === group.label && (
                  <div
                    className="absolute top-full left-0 pt-2 z-50 min-w-[200px]"
                    onMouseEnter={cancelDropdownClose}
                    onMouseLeave={scheduleDropdownClose}
                  >
                    <div className={navDropdownPanelClass(theme)}>
                      {group.items
                        .filter((item) => navItemAllowed(item.href, can))
                        .map((item) => {
                          const Icon = item.icon;
                          const label =
                            "i18nKey" in item && item.i18nKey ? t(item.i18nKey) : item.name;
                          return (
                            <NavLink
                              key={item.href}
                              to={item.href}
                              isActive={isActive(item.href)}
                              theme={theme}
                              onClick={() => setOpenDropdown(null)}
                              className="w-full"
                            >
                              <Icon className="h-4 w-4" />
                              <span>{label}</span>
                            </NavLink>
                          );
                        })}
                    </div>
                  </div>
                )}
              </div>
            ))}
          </nav>

          {/* Right side controls */}
          <div className="flex items-center gap-3 ml-auto">
            <CommandPalette />
            <div className="hidden sm:block">
              <ConnectionStatus />
            </div>
            <HelpMenu
              onOpenShortcuts={() => setShortcutsOpen(true)}
              onOpenAbout={() => setAboutOpen(true)}
            />
            {clusters.length > 0 && (
              <select
                value={selectedClusterId ?? ""}
                onChange={(e) => setSelectedClusterId(e.target.value || null)}
                className={`hidden sm:block text-xs border rounded-md px-2 py-1.5 text-slate-200 max-w-[140px] ${
                  steel
                    ? "nav-steel-select"
                    : aurora
                      ? "nav-aurora-select"
                      : "shell-panel border-primary-700/20"
                }`}
                title="Target cluster"
              >
                <option value="">Default cluster</option>
                {clusters.map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.name}
                  </option>
                ))}
              </select>
            )}
            {canWriteVm ? (
              <Link to="/vms/create" className={createVmButtonClass(theme)}>
                <Plus className="h-3.5 w-3.5" />
                Create VM
              </Link>
            ) : null}

            <ThemePicker />
            <button
              type="button"
              onClick={cycleTheme}
              className={`h-8 w-8 rounded-lg flex items-center justify-center transition-colors shrink-0 ${
                steel
                  ? "text-[#9aa8b8] hover:text-white hover:bg-white/5"
                  : aurora
                    ? "text-[#a89ec8] hover:text-[#f5f3ff] hover:bg-white/5"
                    : "hover:bg-slate-700/50 text-slate-400 hover:text-slate-200"
              }`}
              title="Cycle theme (dark → steel → aurora)"
              aria-label="Cycle theme"
            >
              <Sparkles className={`w-4 h-4 ${aurora ? "text-cyan-300" : ""}`} />
            </button>
            {/* User / Logout */}
            {user && (
              <div
                className={`hidden sm:flex items-center gap-2 pl-3 border-l ${
                  steel
                    ? "border-[rgba(140,160,190,0.2)]"
                    : aurora
                      ? "border-[rgba(167,139,250,0.2)]"
                      : "border-primary-700/30"
                }`}
              >
                <span className="text-xs text-slate-400 flex items-center gap-1.5">
                  <User className="h-3.5 w-3.5" />
                  <span className="hidden lg:inline">{user.username}</span>
                </span>
                <span className="hidden lg:flex items-center gap-0.5 text-[10px] px-1.5 py-0.5 rounded bg-primary-700/30 text-primary-300 font-medium uppercase tracking-wider border border-primary-600/20">
                  <Shield className="h-2.5 w-2.5" />
                  {user.role}
                </span>
                <button
                  onClick={handleLogout}
                  className="flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg hover:bg-red-500/10 hover:text-red-400 text-slate-400 transition-colors text-xs"
                  title="Sign out"
                >
                  <LogOut className="h-3.5 w-3.5" />
                  <span className="hidden sm:inline">Logout</span>
                </button>
              </div>
            )}

            {/* Mobile menu button */}
            <button
              onClick={() => setMobileMenuOpen(!mobileMenuOpen)}
              className="h-8 w-8 rounded-lg hover:bg-slate-700/50 flex md:hidden items-center justify-center transition-colors text-slate-400"
            >
              {mobileMenuOpen ? <X className="h-5 w-5" /> : <Menu className="h-5 w-5" />}
            </button>
          </div>
        </div>
      </header>

      {/* Mobile menu */}
      {mobileMenuOpen && (
        <div className="fixed inset-0 z-40 md:hidden">
          <div
            className="absolute inset-0 bg-black/60 backdrop-blur-sm"
            onClick={() => setMobileMenuOpen(false)}
          />
          <div
            className={`absolute top-14 left-0 right-0 shadow-2xl max-h-[80vh] overflow-y-auto z-50 border-b ${
              steel
                ? "nav-steel-dropdown shell-panel"
                : aurora
                  ? "nav-aurora-dropdown shell-panel"
                  : "shell-panel border-primary-700/30"
            }`}
          >
            {navGroups.map((group) => (
              <div key={group.label} className="px-4 py-3">
                <h3 className="text-xs font-semibold text-slate-500 uppercase tracking-wider mb-2">
                  {group.label}
                </h3>
                <div className="space-y-1">
                  {group.items
                    .filter((item) => navItemAllowed(item.href, can))
                    .map((item) => {
                    const Icon = item.icon;
                    const label =
                      "i18nKey" in item && item.i18nKey ? t(item.i18nKey) : item.name;
                    return (
                      <NavLink
                        key={item.href}
                        to={item.href}
                        isActive={isActive(item.href)}
                        theme={theme}
                        onClick={() => setMobileMenuOpen(false)}
                        className="w-full gap-3 px-3 py-2.5"
                      >
                        <Icon className="w-4 h-4" />
                        <span>{label}</span>
                      </NavLink>
                    );
                  })}
                </div>
              </div>
            ))}

            {/* Mobile Create VM + Logout */}
            <div
              className={`px-4 py-3 space-y-1 border-t ${
                steel
                  ? "border-[rgba(140,160,190,0.2)]"
                  : aurora
                    ? "border-[rgba(167,139,250,0.2)]"
                    : "border-primary-700/30"
              }`}
            >
              {canWriteVm ? (
                <Link
                  to="/vms/create"
                  onClick={() => setMobileMenuOpen(false)}
                  className={`flex items-center gap-3 w-full px-3 py-2.5 rounded-lg text-sm transition-colors ${createVmButtonClass(theme).replace("hidden sm:flex", "flex")}`}
                >
                  <Plus className="w-4 h-4" />
                  <span>Create VM</span>
                </Link>
              ) : null}
              <button
                onClick={handleLogout}
                className="flex items-center gap-3 w-full px-3 py-2.5 rounded-lg text-sm text-red-400 hover:bg-slate-700/50 transition-colors"
              >
                <LogOut className="w-4 h-4" />
                <span>Logout</span>
              </button>
            </div>
          </div>
        </div>
      )}

      <SessionFocusRefresh />
      <SessionExpiryBanner />
      <IncidentBanner />

      {/* Main content */}
      <main
        className={`flex-1 overflow-auto animate-fade-in app-shell py-6 lg:py-8 ${contentClass}`}
      >
        <NamespaceScopeBanner />
        <Breadcrumb />
        <Outlet />
      </main>
      <ZyvorFooter />
      <KeyboardShortcuts open={shortcutsOpen} onClose={() => setShortcutsOpen(false)} />
      <AboutDialog open={aboutOpen} onClose={() => setAboutOpen(false)} />
    </div>
  );
}
