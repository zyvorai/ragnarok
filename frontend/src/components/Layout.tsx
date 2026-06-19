// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useCallback, useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { Outlet, Link, useLocation, useNavigate } from "react-router-dom";
import { Server, Plus, LogOut, User, ChevronDown, X, Menu, Sparkles, Shield, PanelLeft } from "lucide-react";
import CommandPalette from "@/components/CommandPalette";
import ConnectionStatus from "@/components/ConnectionStatus";
import HelpMenu from "@/components/HelpMenu";
import AboutDialog from "@/components/AboutDialog";
import KeyboardShortcuts from "@/components/KeyboardShortcuts";
import SubnavTabs from "@/components/SubnavTabs";
import FinderSidebar from "@/components/shell/FinderSidebar";
import BrowseMegaMenu from "@/components/shell/BrowseMegaMenu";
import PageContextBar from "@/components/shell/PageContextBar";
import ZeusRail from "@/components/zeus/ZeusRail";
import { ZeusContextProvider } from "@/contexts/ZeusContext";
import { ShellUiProvider, useShellUi } from "@/contexts/ShellUiContext";
import { navGroups, isNavItemActive, findNavGroup } from "@/utils/navGroups";
import { resolvePageTitle } from "@/utils/routeLabels";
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
import { navbarShellClass, themeSelectClass } from "@/utils/themeSurface";
import { useFinderStore } from "@/stores/finder";
import type { VmStatus, SseEvent } from "@/types";

function LayoutShell() {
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

  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);
  const [finderMobileOpen, setFinderMobileOpen] = useState(false);
  const [shortcutsOpen, setShortcutsOpen] = useState(false);
  const [aboutOpen, setAboutOpen] = useState(false);
  const [clusters, setClusters] = useState<ClusterInfo[]>([]);
  const { browseOpen, setBrowseOpen, setZeusRailOpen, openBrowse, openZeus, pendingActionsCount } = useShellUi();
  const toggleFinderCollapsed = useFinderStore((s) => s.toggleCollapsed);
  const pageTitle = resolvePageTitle(location.pathname);
  const theme = useThemeStore((s) => s.theme);
  const cycleTheme = useThemeStore((s) => s.cycleTheme);
  const steel = theme === "steel";
  const aurora = theme === "aurora";
  const selectedClusterId = useClusterStore((s) => s.selectedClusterId);
  const setSelectedClusterId = useClusterStore((s) => s.setSelectedClusterId);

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

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === "\\") {
        e.preventDefault();
        if (window.innerWidth < 960) {
          setFinderMobileOpen((o) => !o);
        } else {
          toggleFinderCollapsed();
        }
      }
      if (e.key === "Escape") {
        setBrowseOpen(false);
        setZeusRailOpen(false);
        setFinderMobileOpen(false);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [toggleFinderCollapsed, setBrowseOpen, setZeusRailOpen]);

  useEffect(() => {
    const group = findNavGroup(location.pathname);
    if (group) {
      document.body.setAttribute("data-section", group.sectionId);
    } else {
      document.body.removeAttribute("data-section");
    }
    return () => document.body.removeAttribute("data-section");
  }, [location.pathname]);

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

  const isActive = (href: string) => isNavItemActive(href, location.pathname);

  const isGroupActive = (group: (typeof navGroups)[number]) =>
    group.items.some((item) => isActive(item.href));

  const handleLogout = () => {
    performLogout();
    navigate("/login", { state: { reason: "signed_out" }, replace: true });
  };

  const shellClass =
    steel
      ? "dashboard-steel"
      : aurora
        ? "dashboard-aurora"
        : "bg-[#0A0C11]";
  const contentClass = steel ? "steel-content" : aurora ? "aurora-content" : "";
  const headerClass = `sticky top-0 z-50 flex-shrink-0 border-b ${navbarShellClass(theme)}`;

  return (
    <div className={`h-screen flex flex-col shell-canvas ${shellClass}`}>
      {/* Top Navbar */}
      <header id="app-topnav" className={headerClass}>
        <div className="app-shell flex items-center h-14 gap-2">
          <button
            type="button"
            onClick={() => {
              if (window.innerWidth < 960) {
                setFinderMobileOpen((o) => !o);
              } else {
                toggleFinderCollapsed();
              }
            }}
            className="h-8 w-8 rounded-lg flex items-center justify-center transition-colors shrink-0 hover:bg-slate-700/50 text-slate-400 hover:text-slate-200"
            title="Toggle finder (⌘\)"
            aria-label="Toggle finder sidebar"
          >
            <PanelLeft className="h-4 w-4" />
          </button>
          <Link to="/" className="flex items-center gap-2 mr-4 shrink-0 group">
            <div className="w-8 h-8 rounded-lg bg-primary-600 border border-primary-500/30 flex items-center justify-center shadow-sm">
              <Server className="h-4 w-4 text-white" />
            </div>
            <h1 className="text-xl font-bold text-gradient hidden sm:block">Ragnarok</h1>
          </Link>
          <span className="navbar-page-title hidden lg:inline" title={pageTitle}>
            {pageTitle}
          </span>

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
          <div className="flex items-center gap-2 ml-auto">
            <button
              type="button"
              onClick={openBrowse}
              className="hidden md:inline-flex items-center gap-1.5 px-2.5 py-1.5 text-xs text-slate-400 rounded-lg border border-[#1F2937] hover:border-primary-500/30 hover:text-slate-200 transition-colors"
              aria-expanded={browseOpen}
            >
              Browse
            </button>
            <button
              type="button"
              onClick={openZeus}
              className="hidden md:inline-flex items-center gap-1.5 px-2.5 py-1.5 text-xs text-slate-400 rounded-lg border border-[#1F2937] hover:border-primary-500/30 hover:text-slate-200 transition-colors"
            >
              <Sparkles className="h-3.5 w-3.5" />
              Zeus
              {pendingActionsCount > 0 && (
                <span className="bg-warning/30 text-warning text-[10px] px-1 rounded-full">
                  {pendingActionsCount}
                </span>
              )}
            </button>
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
                className={`hidden sm:block text-xs border rounded-md px-2 py-1.5 text-slate-200 max-w-[140px] ${themeSelectClass(theme)}`}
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
            className="absolute inset-0 bg-black/70"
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
            <div
              className={`px-4 py-3 flex gap-2 border-b ${
                steel
                  ? "border-[rgba(140,160,190,0.2)]"
                  : aurora
                    ? "border-[rgba(167,139,250,0.2)]"
                    : "border-primary-700/30"
              }`}
            >
              <button
                type="button"
                onClick={() => {
                  setMobileMenuOpen(false);
                  openBrowse();
                }}
                className="flex-1 px-3 py-2 rounded-lg text-sm text-slate-300 border border-[#1F2937] hover:border-primary-500/30"
              >
                Browse
              </button>
              <button
                type="button"
                onClick={() => {
                  setMobileMenuOpen(false);
                  openZeus();
                }}
                className="flex-1 px-3 py-2 rounded-lg text-sm text-slate-300 border border-[#1F2937] hover:border-primary-500/30 inline-flex items-center justify-center gap-1.5"
              >
                <Sparkles className="h-3.5 w-3.5" />
                Zeus
              </button>
            </div>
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

      <BrowseMegaMenu />

      <SessionFocusRefresh />
      <SessionExpiryBanner />
      <IncidentBanner />

      <div className="cloudos-body-row">
        {finderMobileOpen && (
          <div
            className="fixed inset-0 z-30 bg-black/50 md:hidden"
            onClick={() => setFinderMobileOpen(false)}
            aria-hidden
          />
        )}
        <FinderSidebar clusters={clusters} mobileOpen={finderMobileOpen} />
        <div className={`cloudos-main flex flex-col ${contentClass}`}>
          <main className="flex-1 overflow-auto animate-fade-in app-shell py-6 lg:py-8">
            <NamespaceScopeBanner />
            <PageContextBar clusters={clusters} />
            <SubnavTabs />
            <Outlet />
          </main>
          <ZyvorFooter />
        </div>
        <ZeusRail />
      </div>
      <KeyboardShortcuts open={shortcutsOpen} onClose={() => setShortcutsOpen(false)} />
      <AboutDialog open={aboutOpen} onClose={() => setAboutOpen(false)} />
    </div>
  );
}

export default function Layout() {
  return (
    <ShellUiProvider>
      <ZeusContextProvider>
        <LayoutShell />
      </ZeusContextProvider>
    </ShellUiProvider>
  );
}
