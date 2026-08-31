// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useCallback, useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { Outlet, Link, useLocation, useNavigate } from "react-router-dom";
import { LogOut, User, X, Menu, Sparkles } from "lucide-react";
import CommandPalette from "@/components/CommandPalette";
import ConnectionStatus from "@/components/ConnectionStatus";
import HelpMenu from "@/components/HelpMenu";
import AboutDialog from "@/components/AboutDialog";
import KeyboardShortcuts from "@/components/KeyboardShortcuts";
import SubnavTabs from "@/components/SubnavTabs";
import ClusterSwitcher from "@/components/shell/ClusterSwitcher";
import NotificationBell from "@/components/shell/NotificationBell";
import PageContextBar from "@/components/shell/PageContextBar";
import ZyraRail from "@/components/zyra/ZyraRail";
import { ZyraContextProvider } from "@/contexts/ZyraContext";
import { ShellUiProvider, useShellUi } from "@/contexts/ShellUiContext";
import { navGroups, isNavItemActive } from "@/utils/navGroups";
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
import { useToastStore } from "@/stores/toast";
import { useSSE } from "@/hooks/useSSE";
import IncidentBanner from "@/components/IncidentBanner";
import SessionExpiryBanner from "@/components/auth/SessionExpiryBanner";
import SessionFocusRefresh from "@/components/auth/SessionFocusRefresh";
import type { VmStatus, SseEvent } from "@/types";

/** Primary Apple-style nav links (flat, not mega-groups). */
const PRIMARY_NAV = [
  { name: "Overview", href: "/" },
  { name: "VMs", href: "/vms" },
  { name: "Confidential", href: "/confidential" },
  { name: "Intelligence", href: "/intelligence" },
  { name: "Platform", href: "/platform/templates" },
  { name: "Settings", href: "/settings" },
] as const;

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
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);
  const [shortcutsOpen, setShortcutsOpen] = useState(false);
  const [aboutOpen, setAboutOpen] = useState(false);
  const [clusters, setClusters] = useState<ClusterInfo[]>([]);
  const { openZyra, pendingActionsCount } = useShellUi();
  const setClusterStore = useClusterStore((s) => s.setClusters);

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

  const pendingGRef = useRef(false);
  const pendingGTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const tag = (e.target as HTMLElement)?.tagName;
      if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return;
      if ((e.target as HTMLElement)?.isContentEditable) return;

      if (e.key === "g" && !e.metaKey && !e.ctrlKey && !e.altKey) {
        pendingGRef.current = true;
        if (pendingGTimerRef.current) clearTimeout(pendingGTimerRef.current);
        pendingGTimerRef.current = setTimeout(() => {
          pendingGRef.current = false;
        }, 800);
        return;
      }
      if (pendingGRef.current) {
        pendingGRef.current = false;
        const map: Record<string, string> = {
          d: "/",
          v: "/vms",
          a: "/intelligence",
          s: "/settings",
          c: "/confidential",
        };
        const dest = map[e.key];
        if (dest) {
          e.preventDefault();
          navigate(dest);
        }
      }
      if (e.key === "c" && !e.metaKey && !e.ctrlKey && !e.altKey && canWriteVm) {
        e.preventDefault();
        navigate("/vms/create");
      }
    };
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("keydown", onKey);
      if (pendingGTimerRef.current) clearTimeout(pendingGTimerRef.current);
    };
  }, [navigate, canWriteVm]);

  useEffect(() => {
    if (!isAuthenticated) return;
    getMyPermissions()
      .then((p) => {
        setPermissions(p.permissions ?? []);
        setAllowedNamespaces(p.allowed_namespaces ?? []);
      })
      .catch(() => undefined);
  }, [isAuthenticated, setPermissions, setAllowedNamespaces]);

  useEffect(() => {
    getClusters()
      .then((list) => {
        setClusters(list);
        setClusterStore(list);
      })
      .catch(() => undefined);
  }, [setClusterStore]);

  const handleSse = useCallback(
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
  useSSE(handleSse);

  const handleLogout = useCallback(async () => {
    await performLogout();
    addToast(t("auth.signedOut", { defaultValue: "Signed out" }), "info");
    navigate("/login");
  }, [addToast, navigate, t]);

  const isActive = useCallback(
    (href: string) => isNavItemActive(href, location.pathname),
    [location.pathname],
  );

  const primaryAllowed = PRIMARY_NAV.filter((item) => {
    if (item.href === "/intelligence") return can("ai_run");
    if (item.href === "/confidential") return can("vm_read");
    return true;
  });

  return (
    <div className="min-h-screen flex flex-col bg-[var(--ed-bg)] text-[var(--ed-ink)]">
      <header id="app-topnav" className="ed-nav">
        <div className="ed-nav-inner">
          <Link to="/" className="ed-nav-brand">
            Ragnarok
          </Link>

          <nav className="ed-nav-links" aria-label="Primary">
            {primaryAllowed.map((item) => (
              <Link
                key={item.href}
                to={item.href}
                className="ed-nav-link"
                aria-current={isActive(item.href) ? "page" : undefined}
              >
                {item.name}
              </Link>
            ))}
          </nav>

          <div className="ed-nav-utils hidden md:flex">
            {canWriteVm ? (
              <Link to="/vms/create" className="ed-nav-cta">
                Create VM
              </Link>
            ) : null}
            <button
              type="button"
              onClick={openZyra}
              className="ed-nav-icon relative"
              title="Ask Zyra"
              aria-label="Ask Zyra"
            >
              <Sparkles className="h-4 w-4" />
              {pendingActionsCount > 0 && (
                <span className="absolute -top-0.5 -right-0.5 bg-[var(--ed-warning)] text-black text-[9px] px-1 rounded-full leading-tight font-semibold">
                  {pendingActionsCount}
                </span>
              )}
            </button>
            <CommandPalette />
            <ConnectionStatus />
            <NotificationBell />
            <HelpMenu
              onOpenShortcuts={() => setShortcutsOpen(true)}
              onOpenAbout={() => setAboutOpen(true)}
            />
            <ClusterSwitcher />
            <ThemePicker />
            {user && (
              <div className="flex items-center gap-2 pl-2 border-l border-[var(--ed-hairline)]">
                <span className="text-xs text-[var(--ed-ink-secondary)] flex items-center gap-1">
                  <User className="h-3.5 w-3.5" />
                  <span className="hidden xl:inline">{user.username}</span>
                </span>
                <button
                  type="button"
                  onClick={handleLogout}
                  className="ed-nav-icon"
                  title="Sign out"
                  aria-label="Sign out"
                >
                  <LogOut className="h-3.5 w-3.5" />
                </button>
              </div>
            )}
          </div>

          <button
            type="button"
            onClick={() => setMobileMenuOpen(!mobileMenuOpen)}
            className="ed-nav-icon md:hidden ml-auto"
            aria-label="Menu"
          >
            {mobileMenuOpen ? <X className="h-5 w-5" /> : <Menu className="h-5 w-5" />}
          </button>
        </div>
      </header>

      {mobileMenuOpen && (
        <div className="fixed inset-0 z-40 md:hidden">
          <div className="absolute inset-0 bg-black/40" onClick={() => setMobileMenuOpen(false)} />
          <div className="absolute top-[var(--ed-nav-h)] left-0 right-0 max-h-[80vh] overflow-y-auto bg-[var(--ed-bg-elevated)] border-b border-[var(--ed-border)] shadow-lg z-50">
            <div className="px-4 py-3 flex gap-2 border-b border-[var(--ed-hairline)]">
              <button
                type="button"
                onClick={() => {
                  setMobileMenuOpen(false);
                  openZyra();
                }}
                className="flex-1 px-3 py-2 rounded-full text-sm text-[var(--ed-accent)] border border-[var(--ed-border)]"
              >
                Zyra
              </button>
              {canWriteVm ? (
                <Link
                  to="/vms/create"
                  onClick={() => setMobileMenuOpen(false)}
                  className="flex-1 px-3 py-2 rounded-full text-sm text-center text-white bg-[var(--ed-accent)]"
                >
                  Create VM
                </Link>
              ) : null}
            </div>
            {navGroups.map((group) => (
              <div key={group.label} className="px-4 py-3">
                <h3 className="text-xs font-medium text-[var(--ed-ink-tertiary)] mb-2">{group.label}</h3>
                <div className="space-y-1">
                  {group.items
                    .filter((item) => navItemAllowed(item.href, can))
                    .map((item) => {
                      const label =
                        "i18nKey" in item && item.i18nKey ? t(item.i18nKey) : item.name;
                      return (
                        <Link
                          key={item.href}
                          to={item.href}
                          onClick={() => setMobileMenuOpen(false)}
                          className={`block px-3 py-2.5 rounded-lg text-sm ${
                            isActive(item.href)
                              ? "text-[var(--ed-accent)] bg-[color-mix(in_srgb,var(--ed-accent)_10%,transparent)]"
                              : "text-[var(--ed-ink)]"
                          }`}
                        >
                          {label}
                        </Link>
                      );
                    })}
                </div>
              </div>
            ))}
            <div className="px-4 py-3 border-t border-[var(--ed-hairline)] flex items-center gap-2">
              <ThemePicker />
              <ClusterSwitcher />
              <NotificationBell />
              <button
                type="button"
                onClick={handleLogout}
                className="ml-auto text-sm text-[var(--ed-danger)]"
              >
                Sign out
              </button>
            </div>
          </div>
        </div>
      )}

      <SessionFocusRefresh />
      <SessionExpiryBanner />
      <IncidentBanner />

      <div className="flex flex-1 min-h-0">
        <div className="flex-1 flex flex-col min-w-0">
          <main className="flex-1 overflow-auto">
            <div className="ed-wrap px-4 sm:px-6 py-2">
              <NamespaceScopeBanner />
              <PageContextBar clusters={clusters} />
              <SubnavTabs />
            </div>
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
