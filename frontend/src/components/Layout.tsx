// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useCallback, useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { Outlet, Link, useLocation, useNavigate } from "react-router-dom";
import { Server, Plus, LogOut, User, ChevronDown, X, Menu, Sparkles, Shield, PanelLeft, LayoutGrid } from "lucide-react";
import CommandPalette from "@/components/CommandPalette";
import ConnectionStatus from "@/components/ConnectionStatus";
import HelpMenu from "@/components/HelpMenu";
import AboutDialog from "@/components/AboutDialog";
import KeyboardShortcuts from "@/components/KeyboardShortcuts";
import SubnavTabs from "@/components/SubnavTabs";
import BrowseMegaMenu from "@/components/shell/BrowseMegaMenu";
import FinderSidebar from "@/components/shell/FinderSidebar";
import ClusterSwitcher from "@/components/shell/ClusterSwitcher";
import NotificationBell from "@/components/shell/NotificationBell";
import { useFinderStore } from "@/stores/finder";
import PageContextBar from "@/components/shell/PageContextBar";
import ZyraRail from "@/components/zyra/ZyraRail";
import { ZyraContextProvider } from "@/contexts/ZyraContext";
import { ShellUiProvider, useShellUi } from "@/contexts/ShellUiContext";
import { navGroups, isNavItemActive, findNavGroup } from "@/utils/navGroups";
import { resolvePageTitle } from "@/utils/routeLabels";
import NavLink, {
  createVmButtonClass,
  navDropdownPanelClass,
  navGroupButtonClass,
} from "@/components/NavLink";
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
import { navbarShellClass } from "@/utils/themeSurface";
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
  const [openDropdownCoords, setOpenDropdownCoords] = useState({ top: 0, left: 0 });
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
    (label: string, anchor: HTMLElement) => {
      cancelDropdownClose();
      const rect = anchor.getBoundingClientRect();
      setOpenDropdownCoords({ top: rect.bottom + 8, left: rect.left });
      setOpenDropdown(label);
    },
    [cancelDropdownClose],
  );

  useEffect(() => () => cancelDropdownClose(), [cancelDropdownClose]);

  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);
  const [mobileFinderOpen, setMobileFinderOpen] = useState(false);
  const [shortcutsOpen, setShortcutsOpen] = useState(false);
  const [aboutOpen, setAboutOpen] = useState(false);
  const [clusters, setClusters] = useState<ClusterInfo[]>([]);
  const { browseOpen, setBrowseOpen, setZyraRailOpen, openBrowse, openZyra, pendingActionsCount } = useShellUi();
  const pageTitle = resolvePageTitle(location.pathname);
  const theme = useThemeStore((s) => s.theme);
  const steel = theme === "steel";
  const aurora = theme === "aurora";
  const setClusterStore = useClusterStore((s) => s.setClusters);
  const finderCollapsed = useFinderStore((s) => s.collapsed);
  const toggleFinderCollapsed = useFinderStore((s) => s.toggleCollapsed);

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

  // "g d/v/a/s" go-to sequences, bare "c" for Create VM, and "⌘\" to
  // toggle the finder rail — matches what KeyboardShortcuts.tsx has always
  // advertised but, until now, none of this actually existed.
  const pendingGRef = useRef(false);
  const pendingGTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.altKey) return;
      const tag = (e.target as HTMLElement)?.tagName;
      const typing =
        tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || (e.target as HTMLElement)?.isContentEditable;
      if (typing || browseOpen || shortcutsOpen || aboutOpen) return;

      if ((e.metaKey || e.ctrlKey) && e.key === "\\") {
        e.preventDefault();
        toggleFinderCollapsed();
        return;
      }
      if (e.metaKey || e.ctrlKey) return;

      if (pendingGRef.current) {
        pendingGRef.current = false;
        if (pendingGTimerRef.current) clearTimeout(pendingGTimerRef.current);
        const dest: Record<string, string> = { d: "/", v: "/vms", a: "/intelligence", s: "/settings" };
        const to = dest[e.key];
        if (to) {
          e.preventDefault();
          navigate(to);
        }
        return;
      }
      if (e.key === "g") {
        pendingGRef.current = true;
        pendingGTimerRef.current = setTimeout(() => {
          pendingGRef.current = false;
        }, 600);
        return;
      }
      if (e.key === "c") {
        if (!canWriteVm) return;
        e.preventDefault();
        navigate("/vms/create");
      }
    };
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("keydown", onKey);
      if (pendingGTimerRef.current) clearTimeout(pendingGTimerRef.current);
    };
  }, [navigate, canWriteVm, browseOpen, shortcutsOpen, aboutOpen, toggleFinderCollapsed]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setBrowseOpen(false);
        setZyraRailOpen(false);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [setBrowseOpen, setZyraRailOpen]);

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
    setMobileFinderOpen(false);
    setMobileMenuOpen(false);
  }, [location.pathname]);

  useEffect(() => {
    getClusters()
      .then((c) => {
        setClusters(c);
        setClusterStore(c);
      })
      .catch(() => {
        setClusters([]);
        setClusterStore([]);
      });
  }, [setClusterStore]);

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
          <Link to="/" className="flex items-center gap-2 mr-4 shrink-0 group">
            <div className="icon-tile-sm bg-primary-600 border border-primary-500/30 shadow-sm">
              <Server className="h-4 w-4 text-white" />
            </div>
            <h1 className="text-xl font-bold text-gradient hidden sm:block">Ragnarok</h1>
          </Link>
          <div className="flex items-center gap-2 flex-1 min-w-0 overflow-x-auto scrollbar-none">
          <span className="navbar-page-title hidden 2xl:inline shrink-0" title={pageTitle}>
            {pageTitle}
          </span>

          {/* Desktop Navigation Groups */}
          <nav className="flex items-center gap-1 shrink-0">
            {navGroups.map((group, idx) => {
              const GroupIcon = group.items[0]?.icon;
              return (
              <div
                key={group.label}
                className="relative flex items-center"
              >
                {idx > 0 && (
                  <span
                    aria-hidden
                    className="h-5 w-px bg-slate-700/60 mx-1 shrink-0"
                  />
                )}
                <div
                  onMouseEnter={(e) => openNavDropdown(group.label, e.currentTarget)}
                  onMouseLeave={scheduleDropdownClose}
                >
                <button
                  type="button"
                  onClick={(e) => {
                    if (openDropdown === group.label) {
                      setOpenDropdown(null);
                      return;
                    }
                    const rect = e.currentTarget.getBoundingClientRect();
                    setOpenDropdownCoords({ top: rect.bottom + 8, left: rect.left });
                    setOpenDropdown(group.label);
                  }}
                  className={`nav-icon-glass ${navGroupButtonClass(isGroupActive(group), theme)}`}
                  data-active={isGroupActive(group)}
                  title={group.label}
                  aria-label={group.label}
                >
                  {GroupIcon && <GroupIcon className="h-3.5 w-3.5" />}
                  <span className="hidden 2xl:inline">{group.label}</span>
                  <ChevronDown className="h-3.5 w-3.5" />
                </button>

                {openDropdown === group.label && (
                  <div
                    style={{ position: "fixed", top: openDropdownCoords.top, left: openDropdownCoords.left }}
                    className="z-50 min-w-[200px]"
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
              </div>
              );
            })}
          </nav>

          {/* Right side controls (desktop only — mobile equivalents live in the hamburger menu below) */}
          <div className="hidden md:flex items-center gap-2 ml-auto shrink-0">
            <button
              type="button"
              onClick={openBrowse}
              className="nav-icon-glass relative h-8 w-8 inline-flex items-center justify-center text-slate-400 rounded-lg border border-[#1F2937] hover:border-primary-500/30 hover:text-slate-200 transition-colors shrink-0"
              aria-expanded={browseOpen}
              title="Browse all pages"
              aria-label="Browse all pages"
            >
              <LayoutGrid className="h-3.5 w-3.5" />
            </button>
            <button
              type="button"
              onClick={openZyra}
              className="nav-icon-glass relative h-8 w-8 inline-flex items-center justify-center text-slate-400 rounded-lg border border-[#1F2937] hover:border-primary-500/30 hover:text-slate-200 transition-colors shrink-0"
              title="Ask Zyra"
              aria-label="Ask Zyra"
            >
              <Sparkles className="h-3.5 w-3.5" />
              {pendingActionsCount > 0 && (
                <span className="absolute -top-1 -right-1 bg-warning/30 text-warning text-[10px] px-1 rounded-full leading-tight">
                  {pendingActionsCount}
                </span>
              )}
            </button>
            <CommandPalette />
            <div className="shrink-0">
              <ConnectionStatus />
            </div>
            <NotificationBell />
            <HelpMenu
              onOpenShortcuts={() => setShortcutsOpen(true)}
              onOpenAbout={() => setAboutOpen(true)}
            />
            <ClusterSwitcher />
            {canWriteVm ? (
              <Link to="/vms/create" className={`${createVmButtonClass(theme)} shrink-0`}>
                <Plus className="h-3.5 w-3.5" />
                Create VM
              </Link>
            ) : null}

            <ThemePicker />
            <button
              type="button"
              onClick={toggleFinderCollapsed}
              className={`nav-icon-glass h-8 w-8 rounded-lg hidden md:flex items-center justify-center transition-colors shrink-0 ${
                steel
                  ? "text-[#9aa8b8] hover:text-white hover:bg-white/5"
                  : aurora
                    ? "text-[#a89ec8] hover:text-[#f5f3ff] hover:bg-white/5"
                    : "hover:bg-slate-700/50 text-slate-400 hover:text-slate-200"
              }`}
              title="Toggle finder sidebar (⌘\\)"
              aria-label="Toggle finder sidebar"
              aria-pressed={!finderCollapsed}
            >
              <PanelLeft className="w-4 h-4" />
            </button>
            {/* User / Logout */}
            {user && (
              <div
                className={`flex items-center gap-2 pl-3 border-l shrink-0 ${
                  steel
                    ? "border-[rgba(140,160,190,0.2)]"
                    : aurora
                      ? "border-[rgba(167,139,250,0.2)]"
                      : "border-primary-700/30"
                }`}
              >
                <span className="text-xs text-slate-400 flex items-center gap-1.5">
                  <User className="h-3.5 w-3.5" />
                  <span className="hidden 2xl:inline">{user.username}</span>
                </span>
                <span className="hidden 2xl:flex items-center gap-0.5 text-[10px] px-1.5 py-0.5 rounded bg-primary-700/30 text-primary-300 font-medium uppercase tracking-wider border border-primary-600/20">
                  <Shield className="h-2.5 w-2.5" />
                  {user.role}
                </span>
                <button
                  onClick={handleLogout}
                  className="flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg hover:bg-red-500/10 hover:text-red-400 text-slate-400 transition-colors text-xs"
                  title="Sign out"
                >
                  <LogOut className="h-3.5 w-3.5" />
                  <span className="hidden 2xl:inline">Logout</span>
                </button>
              </div>
            )}
          </div>
          </div>

          {/* Mobile menu button */}
          <button
            onClick={() => setMobileMenuOpen(!mobileMenuOpen)}
            className="h-8 w-8 rounded-lg hover:bg-slate-700/50 flex md:hidden items-center justify-center transition-colors text-slate-400 shrink-0"
          >
            {mobileMenuOpen ? <X className="h-5 w-5" /> : <Menu className="h-5 w-5" />}
          </button>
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
                  openZyra();
                }}
                className="flex-1 px-3 py-2 rounded-lg text-sm text-slate-300 border border-[#1F2937] hover:border-primary-500/30 inline-flex items-center justify-center gap-1.5"
              >
                <Sparkles className="h-3.5 w-3.5" />
                Zyra
              </button>
            </div>
            <div
              className={`px-4 py-3 flex items-center gap-2 border-b ${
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
                  setMobileFinderOpen(true);
                }}
                className="flex-1 px-3 py-2 rounded-lg text-sm text-slate-300 border border-[#1F2937] hover:border-primary-500/30 inline-flex items-center justify-center gap-1.5"
              >
                <PanelLeft className="h-3.5 w-3.5" />
                Finder
              </button>
              <NotificationBell />
              <ClusterSwitcher />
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
        {mobileFinderOpen && (
          <div
            className="fixed inset-0 z-30 bg-black/70 md:hidden"
            onClick={() => setMobileFinderOpen(false)}
            aria-hidden="true"
          />
        )}
        <FinderSidebar clusters={clusters} mobileOpen={mobileFinderOpen} />
        <div className={`cloudos-main flex flex-col ${contentClass}`}>
          <main className="flex-1 overflow-auto animate-fade-in app-shell py-6 lg:py-8">
            <NamespaceScopeBanner />
            <PageContextBar clusters={clusters} />
            <SubnavTabs />
            <Outlet />
          </main>
        </div>
        <ZyraRail />
      </div>
      <KeyboardShortcuts open={shortcutsOpen} onClose={() => setShortcutsOpen(false)} />
      <AboutDialog open={aboutOpen} onClose={() => setAboutOpen(false)} />
    </div>
  );
}

export default function Layout() {
  return (
    <ShellUiProvider>
      <ZyraContextProvider>
        <LayoutShell />
      </ZyraContextProvider>
    </ShellUiProvider>
  );
}
