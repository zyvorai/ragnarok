// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useMemo, useState } from "react";
import { useNavigate } from "react-router-dom";
import { Command, Search, Server, LayoutDashboard, Brain, Boxes, Play, Square, Monitor } from "lucide-react";
import { useVmStore } from "@/stores/vm";
import { startVm, stopVm } from "@/services/api";
import { useToastStore } from "@/stores/toast";
import { usePermissions } from "@/hooks/usePermissions";
import { navItemAllowed } from "@/utils/navPermissions";

const PAGES = [
  { id: "home", label: "Dashboard", href: "/", icon: LayoutDashboard, kind: "nav" as const },
  { id: "vms", label: "Virtual Machines", href: "/vms", icon: Server, kind: "nav" as const },
  { id: "create", label: "Create VM", href: "/vms/create", icon: Server, kind: "nav" as const },
  { id: "ai", label: "Intelligence", href: "/intelligence", icon: Brain, kind: "nav" as const },
  { id: "ipam", label: "IPAM", href: "/ipam", icon: Boxes, kind: "nav" as const },
  { id: "incidents", label: "Incidents", href: "/incidents", icon: Server, kind: "nav" as const },
  { id: "dr", label: "Disaster recovery", href: "/disaster-recovery", icon: Boxes, kind: "nav" as const },
  { id: "netpol", label: "Network policies", href: "/network-policies", icon: Boxes, kind: "nav" as const },
  { id: "security", label: "Security", href: "/security", icon: Boxes, kind: "nav" as const },
  { id: "settings", label: "Settings", href: "/settings", icon: Boxes, kind: "nav" as const },
  { id: "platform", label: "Platform — Templates", href: "/platform/templates", icon: Boxes, kind: "nav" as const },
  { id: "backups", label: "Platform — Backups", href: "/platform/backups", icon: Boxes, kind: "nav" as const },
  { id: "gitops", label: "Platform — GitOps", href: "/platform/gitops", icon: Boxes, kind: "nav" as const },
];

type PaletteItem = {
  id: string;
  label: string;
  href?: string;
  icon: typeof Server;
  meta?: string;
  kind: "nav" | "vm" | "action";
  vmId?: string;
  action?: "start" | "stop" | "console";
};

export default function CommandPalette() {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const navigate = useNavigate();
  const vms = useVmStore((s) => s.vms);
  const addToast = useToastStore((s) => s.addToast);
  const { can, canWriteVm } = usePermissions();

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === "k") {
        e.preventDefault();
        setOpen((o) => !o);
      }
      if (e.key === "Escape") setOpen(false);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const items = useMemo((): PaletteItem[] => {
    const q = query.trim().toLowerCase();
    const pageHits: PaletteItem[] = PAGES.filter(
      (p) =>
        (!p.href || navItemAllowed(p.href, can)) &&
        (p.id !== "create" || canWriteVm) &&
        (!q || p.label.toLowerCase().includes(q) || (p.href && p.href.includes(q))),
    ).map((p) => ({ ...p, kind: "nav" as const }));

    const vmHits: PaletteItem[] = vms
      .filter((v) => !q || v.name.toLowerCase().includes(q) || v.namespace.includes(q))
      .slice(0, 8)
      .flatMap((v) => {
        const base: PaletteItem[] = [
          {
            id: `vm-${v.id}`,
            label: `${v.namespace}/${v.name}`,
            href: `/vms/${encodeURIComponent(v.id)}`,
            icon: Server,
            meta: v.status,
            kind: "vm",
            vmId: v.id,
          },
        ];
        if (canWriteVm && v.status === "stopped") {
          base.push({
            id: `start-${v.id}`,
            label: `Start ${v.name}`,
            icon: Play,
            kind: "action",
            vmId: v.id,
            action: "start",
          });
        }
        if (canWriteVm && v.status === "running") {
          base.push(
            {
              id: `stop-${v.id}`,
              label: `Stop ${v.name}`,
              icon: Square,
              kind: "action",
              vmId: v.id,
              action: "stop",
            },
            {
              id: `console-${v.id}`,
              label: `Console: ${v.name}`,
              href: `/vms/${encodeURIComponent(v.id)}`,
              icon: Monitor,
              kind: "action",
              action: "console",
            },
          );
        }
        return base;
      });

    return [...pageHits, ...vmHits];
  }, [query, vms, can, canWriteVm]);

  const run = useCallback(
    async (item: PaletteItem) => {
      if (item.kind === "action" && item.vmId) {
        try {
          if (item.action === "start") {
            await startVm(item.vmId);
            addToast("VM starting", "success");
          } else if (item.action === "stop") {
            await stopVm(item.vmId);
            addToast("VM stopping", "success");
          } else if (item.action === "console" && item.href) {
            navigate(item.href);
            setOpen(false);
            return;
          }
          useVmStore.getState().fetchVms(undefined, true);
        } catch {
          addToast("Action failed", "error");
        }
        setOpen(false);
        setQuery("");
        return;
      }
      if (item.href) {
        navigate(item.href);
        setOpen(false);
        setQuery("");
      }
    },
    [navigate, addToast],
  );

  if (!open) {
    return (
      <button
        type="button"
        onClick={() => setOpen(true)}
        className="hidden md:flex items-center gap-2 px-3 py-1.5 text-xs text-slate-500 bg-surface-100 border border-primary-700/20 rounded-lg hover:border-primary-500/40 transition-colors"
        title="Command palette (⌘K)"
      >
        <Search className="h-3.5 w-3.5" />
        <span>Search</span>
        <kbd className="font-mono text-[10px] text-slate-600">⌘K</kbd>
      </button>
    );
  }

  return (
    <div
      className="fixed inset-0 z-[100] flex items-start justify-center pt-[12vh] px-4 bg-black/60 backdrop-blur-sm"
      role="dialog"
      aria-modal="true"
      onClick={() => setOpen(false)}
    >
      <div
        className="w-full max-w-lg glass-card rounded-xl border border-primary-700/30 shadow-2xl overflow-hidden"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center gap-2 px-4 py-3 border-b border-primary-700/20">
          <Command className="h-4 w-4 text-primary-400" />
          <input
            autoFocus
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search pages, VMs, actions…"
            className="flex-1 bg-transparent text-sm text-white placeholder-slate-500 outline-none"
          />
        </div>
        <ul className="max-h-80 overflow-y-auto py-2">
          {items.length === 0 ? (
            <li className="px-4 py-6 text-sm text-slate-500 text-center">No matches</li>
          ) : (
            items.map((item) => {
              const Icon = item.icon;
              return (
                <li key={item.id}>
                  <button
                    type="button"
                    className="w-full flex items-center gap-3 px-4 py-2.5 text-left hover:bg-surface-50"
                    onClick={() => void run(item)}
                  >
                    <Icon className="h-4 w-4 text-primary-400 shrink-0" />
                    <span className="text-sm text-white flex-1 truncate">{item.label}</span>
                    {item.meta && (
                      <span className="text-xs text-slate-500 capitalize">{item.meta}</span>
                    )}
                  </button>
                </li>
              );
            })
          )}
        </ul>
      </div>
    </div>
  );
}
