// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { LucideIcon } from "lucide-react";
import {
  Activity,
  AlertTriangle,
  BarChart3,
  Boxes,
  Brain,
  Camera,
  Cloud,
  GitBranch,
  HardDrive,
  LayoutDashboard,
  Lock,
  Network,
  Puzzle,
  Radar,
  Server,
  Settings as SettingsIcon,
  Shield,
  ShieldCheck,
  User,
} from "lucide-react";

export type NavItem = {
  name: string;
  href: string;
  icon: LucideIcon;
  i18nKey?: string;
};

export type NavSectionId = "overview" | "infrastructure" | "intelligence" | "tools";

export type NavGroup = {
  label: string;
  sectionId: NavSectionId;
  /** First item used as section landing link in breadcrumbs. */
  href: string;
  items: readonly NavItem[];
};

export const navGroups: readonly NavGroup[] = [
  {
    label: "Overview",
    sectionId: "overview",
    href: "/",
    items: [
      { name: "Dashboard", href: "/", icon: LayoutDashboard, i18nKey: "nav.dashboard" },
      { name: "Metrics", href: "/metrics", icon: BarChart3, i18nKey: "nav.metrics" },
      { name: "Observability", href: "/observability", icon: Radar, i18nKey: "nav.observability" },
      { name: "Incidents", href: "/incidents", icon: AlertTriangle, i18nKey: "nav.incidents" },
    ],
  },
  {
    label: "Infrastructure",
    sectionId: "infrastructure",
    href: "/vms",
    items: [
      { name: "Virtual Machines", href: "/vms", icon: Server, i18nKey: "nav.vms" },
      { name: "Templates", href: "/platform/templates", icon: Boxes, i18nKey: "nav.templates" },
      { name: "Clusters", href: "/platform/clusters", icon: Cloud, i18nKey: "nav.clusters" },
      { name: "Backups", href: "/platform/backups", icon: Camera, i18nKey: "nav.backups" },
      { name: "DR Wizard", href: "/disaster-recovery", icon: Camera, i18nKey: "nav.dr" },
      { name: "GitOps", href: "/platform/gitops", icon: GitBranch, i18nKey: "nav.gitops" },
      { name: "Networks", href: "/networks", icon: Network, i18nKey: "nav.networks" },
      { name: "Net policies", href: "/network-policies", icon: ShieldCheck, i18nKey: "nav.netpol" },
      { name: "Security groups", href: "/security-groups", icon: Lock, i18nKey: "nav.secgroups" },
      { name: "IPAM", href: "/ipam", icon: Network, i18nKey: "nav.ipam" },
      { name: "Storage", href: "/storage", icon: HardDrive, i18nKey: "nav.storage" },
    ],
  },
  {
    label: "Intelligence",
    sectionId: "intelligence",
    href: "/intelligence",
    items: [
      { name: "Intelligence", href: "/intelligence", icon: Brain, i18nKey: "nav.ai" },
      { name: "Confidential", href: "/confidential", icon: Lock, i18nKey: "nav.confidential" },
      { name: "Security", href: "/security", icon: ShieldCheck, i18nKey: "nav.security" },
      { name: "Extensions", href: "/plugins", icon: Puzzle, i18nKey: "nav.plugins" },
    ],
  },
  {
    label: "Tools",
    sectionId: "tools",
    href: "/activity",
    items: [
      { name: "Activity", href: "/activity", icon: Activity, i18nKey: "nav.activity" },
      { name: "API Playground", href: "/api-playground", icon: Shield },
      { name: "Settings", href: "/settings", icon: SettingsIcon, i18nKey: "nav.settings" },
      { name: "Users", href: "/users", icon: User, i18nKey: "nav.users" },
      { name: "Roles", href: "/roles", icon: Shield, i18nKey: "nav.roles" },
    ],
  },
] as const;

/** Whether a nav href matches the current pathname. */
export function isNavItemActive(href: string, pathname: string): boolean {
  if (href === "/") return pathname === "/";
  if (href.startsWith("/platform/")) return pathname === href;
  return pathname.startsWith(href);
}

/** Nav section (Overview, Infrastructure, …) for the current route, if any. */
export function findNavGroup(pathname: string): NavGroup | null {
  for (const group of navGroups) {
    if (group.items.some((item) => isNavItemActive(item.href, pathname))) {
      return group;
    }
  }
  return null;
}

/** Flat list of all nav items with group metadata (Browse / Spotlight). */
export function allNavItems(): Array<NavItem & { groupLabel: string; sectionId: NavSectionId }> {
  return navGroups.flatMap((group) =>
    group.items.map((item) => ({
      ...item,
      groupLabel: group.label,
      sectionId: group.sectionId,
    })),
  );
}
