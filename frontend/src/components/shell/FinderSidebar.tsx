// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Link, useLocation } from "react-router-dom";
import { useTranslation } from "react-i18next";
import {
  Activity,
  AlertTriangle,
  Brain,
  ChevronLeft,
  LayoutDashboard,
  Lock,
  MessageSquare,
  Server,
  Timer,
} from "lucide-react";
import { findNavGroup, isNavItemActive } from "@/utils/navGroups";
import { usePermissions } from "@/hooks/usePermissions";
import { navItemAllowed } from "@/utils/navPermissions";
import { useFinderStore } from "@/stores/finder";
import { useClusterStore } from "@/stores/cluster";
import { useShellUi } from "@/contexts/ShellUiContext";

const OPERATIONS_LINKS = [
  { href: "/vms", label: "Virtual Machines", icon: Server },
  { href: "/activity", label: "Activity", icon: Activity },
  { href: "/incidents", label: "Incidents", icon: AlertTriangle },
];

const AI_LINKS = [
  { href: "/intelligence", label: "Intelligence", icon: Brain, prompt: null },
  { href: "/intelligence", label: "Zyra", icon: MessageSquare, prompt: "Why is the cluster degraded?" },
  { href: "/confidential", label: "Confidential Hub", icon: Lock, prompt: null },
  { href: "/ephemera", label: "Ephemera VMs", icon: Timer, prompt: null },
];

type Props = {
  clusters: { id: string; name: string }[];
  mobileOpen?: boolean;
};

export default function FinderSidebar({ clusters, mobileOpen }: Props) {
  const { pathname } = useLocation();
  const { t } = useTranslation();
  const { can } = usePermissions();
  const collapsed = useFinderStore((s) => s.collapsed);
  const favorites = useFinderStore((s) => s.favorites);
  const pinned = useFinderStore((s) => s.pinned);
  const toggleCollapsed = useFinderStore((s) => s.toggleCollapsed);
  const { openBrowse } = useShellUi();
  const selectedClusterId = useClusterStore((s) => s.selectedClusterId);
  const group = findNavGroup(pathname);

  const clusterName =
    clusters.find((c) => c.id === selectedClusterId)?.name ?? "Default cluster";

  const renderLink = (href: string, label: string, Icon: typeof Server) => {
    if (!navItemAllowed(href, can)) return null;
    const active = isNavItemActive(href, pathname);
    return (
      <Link
        key={href + label}
        to={href}
        className={`finder-item ${active ? "active" : ""}`}
      >
        <Icon className="h-4 w-4 shrink-0" />
        <span className="truncate">{label}</span>
      </Link>
    );
  };

  const sidebarClass = [
    "finder-sidebar",
    collapsed && !mobileOpen ? "collapsed" : "",
    mobileOpen ? "open-mobile" : "",
  ]
    .filter(Boolean)
    .join(" ");

  return (
    <aside className={sidebarClass} aria-label="Finder navigation">
      <div className="finder-toolbar">
        <span className="finder-toolbar-title">Finder</span>
        <button
          type="button"
          onClick={toggleCollapsed}
          className="finder-item !w-auto !p-1"
          title="Hide sidebar"
          aria-label="Hide sidebar"
        >
          <ChevronLeft className="h-4 w-4" />
        </button>
      </div>

      <div className="flex-1 overflow-y-auto">
        <div className="finder-section">
          <div className="finder-section-toggle">Favorites</div>
          <div className="finder-section-body">
            {renderLink("/", t("nav.dashboard"), LayoutDashboard)}
            {favorites
              .filter((h) => h !== "/")
              .map((href) => {
                const item = OPERATIONS_LINKS.find((l) => l.href === href);
                if (item) return renderLink(item.href, item.label, item.icon);
                if (href === "/intelligence") return renderLink(href, "Intelligence", Brain);
                return renderLink(href, href, Server);
              })}
          </div>
        </div>

        <div className="finder-section">
          <div className="finder-section-toggle">Operations</div>
          <div className="finder-section-body">
            {OPERATIONS_LINKS.map((l) => renderLink(l.href, l.label, l.icon))}
          </div>
        </div>

        <div className="finder-section">
          <div className="finder-section-toggle">Intelligence</div>
          <div className="finder-section-body">
            {AI_LINKS.map((l) =>
              navItemAllowed(l.href, can) ? (
                <Link
                  key={l.label}
                  to={l.prompt ? `${l.href}?tab=zeus&q=${encodeURIComponent(l.prompt)}` : l.href}
                  className={`finder-item ${isNavItemActive(l.href, pathname) ? "active" : ""}`}
                >
                  <l.icon className="h-4 w-4 shrink-0" />
                  <span className="truncate">{l.label}</span>
                </Link>
              ) : null,
            )}
          </div>
        </div>

        {pinned.length > 0 && (
          <div className="finder-section">
            <div className="finder-section-toggle">Pinned</div>
            <div className="finder-section-body">
              {pinned.map((href) => renderLink(href, href, Server))}
            </div>
          </div>
        )}

        <button type="button" className="finder-item mx-2 mt-2" onClick={openBrowse}>
          <span className="text-slate-500">⋯</span>
          <span>Browse all pages</span>
        </button>
      </div>

      <div className="finder-footer">
        <div className="font-semibold text-slate-300 mb-1">Workspace</div>
        <div>{clusterName}</div>
        {group && <div className="mt-1 text-[10px] uppercase tracking-wide">{group.label}</div>}
      </div>
    </aside>
  );
}
