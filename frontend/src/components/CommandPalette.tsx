// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useNavigate } from "react-router-dom";
import {
  Camera,
  Cloud,
  Command,
  FolderOpen,
  HardDrive,
  Network,
  Play,
  Search,
  Server,
  Square,
  Monitor,
} from "lucide-react";
import { useVmStore } from "@/stores/vm";
import {
  startVm,
  stopVm,
  listNamespaces,
  getVolumes,
  getNetworks,
  getBackupPolicies,
} from "@/services/api";
import { useToastStore } from "@/stores/toast";
import { usePermissions } from "@/hooks/usePermissions";
import { useShellUi } from "@/contexts/ShellUiContext";
import { useClusterStore } from "@/stores/cluster";
import { useNavSearch } from "@/hooks/useNavSearch";
import { useOnboardingStore } from "@/stores/onboarding";

type PaletteItem = {
  id: string;
  label: string;
  href?: string;
  icon: typeof Server;
  meta?: string;
  kind: "nav" | "vm" | "action" | "cluster" | "namespace" | "storage" | "network" | "backup";
  vmId?: string;
  action?: "start" | "stop" | "console";
  clusterId?: string | null;
};

const NAMESPACE_CACHE_MS = 60_000;
let namespaceCache: { at: number; names: string[] } | null = null;

const RESOURCE_CACHE_MS = 60_000;
let volumeCache: { at: number; items: import("@/types").Volume[] } | null = null;
let networkCache: { at: number; items: import("@/types").Network[] } | null = null;
let backupCache: { at: number; items: import("@/types").BackupPolicy[] } | null = null;

export default function CommandPalette() {
  const { spotlightOpen, setSpotlightOpen, openSpotlight } = useShellUi();
  const [query, setQuery] = useState("");
  const navigate = useNavigate();
  const vms = useVmStore((s) => s.vms);
  const addToast = useToastStore((s) => s.addToast);
  const { canWriteVm } = usePermissions();
  const panelRef = useRef<HTMLDivElement>(null);
  const { flatItems: navFlatItems, label: navLabel } = useNavSearch(query);
  const clusters = useClusterStore((s) => s.clusters);
  const selectedClusterId = useClusterStore((s) => s.selectedClusterId);
  const setSelectedClusterId = useClusterStore((s) => s.setSelectedClusterId);
  const [namespaces, setNamespaces] = useState<string[]>(namespaceCache?.names ?? []);
  const [volumes, setVolumes] = useState<import("@/types").Volume[]>(volumeCache?.items ?? []);
  const [networks, setNetworks] = useState<import("@/types").Network[]>(networkCache?.items ?? []);
  const [backups, setBackups] = useState<import("@/types").BackupPolicy[]>(
    backupCache?.items ?? [],
  );

  useEffect(() => {
    if (!spotlightOpen) return;
    if (namespaceCache && Date.now() - namespaceCache.at < NAMESPACE_CACHE_MS) return;
    listNamespaces()
      .then((r) => {
        const names = r.items.map((n) => n.name);
        namespaceCache = { at: Date.now(), names };
        setNamespaces(names);
      })
      .catch(() => {});
  }, [spotlightOpen]);

  useEffect(() => {
    if (!spotlightOpen) return;
    if (!volumeCache || Date.now() - volumeCache.at >= RESOURCE_CACHE_MS) {
      getVolumes({ per_page: 200 })
        .then((r) => {
          volumeCache = { at: Date.now(), items: r.items };
          setVolumes(r.items);
        })
        .catch(() => {});
    }
    if (!networkCache || Date.now() - networkCache.at >= RESOURCE_CACHE_MS) {
      getNetworks({ per_page: 200 })
        .then((r) => {
          networkCache = { at: Date.now(), items: r.items };
          setNetworks(r.items);
        })
        .catch(() => {});
    }
    if (!backupCache || Date.now() - backupCache.at >= RESOURCE_CACHE_MS) {
      getBackupPolicies()
        .then((items) => {
          backupCache = { at: Date.now(), items };
          setBackups(items);
        })
        .catch(() => {});
    }
  }, [spotlightOpen]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === "k") {
        e.preventDefault();
        setSpotlightOpen((o) => !o);
        return;
      }
      if (!spotlightOpen) return;
      if (e.key === "Escape") {
        setSpotlightOpen(false);
        return;
      }
      // Focus trap: spotlight has one focusable control (the input) plus
      // result buttons — cycle Tab within the panel rather than letting it
      // escape into the page underneath.
      if (e.key === "Tab") {
        const focusable = panelRef.current?.querySelectorAll<HTMLElement>(
          'button, [href], input, select, textarea, [tabindex]:not([tabindex="-1"])',
        );
        if (!focusable || focusable.length === 0) return;
        const first = focusable[0];
        const last = focusable[focusable.length - 1];
        if (e.shiftKey && document.activeElement === first) {
          e.preventDefault();
          last.focus();
        } else if (!e.shiftKey && document.activeElement === last) {
          e.preventDefault();
          first.focus();
        }
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [setSpotlightOpen, spotlightOpen]);

  useEffect(() => {
    if (!spotlightOpen) return;
    const prevOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    useOnboardingStore.getState().markSpotlightOpened();
    return () => {
      document.body.style.overflow = prevOverflow;
    };
  }, [spotlightOpen]);

  const items = useMemo((): PaletteItem[] => {
    const q = query.trim().toLowerCase();
    const pageHits: PaletteItem[] = navFlatItems
      .filter((p) => !(p.href === "/vms/create" && !canWriteVm))
      .map((p) => ({
        id: p.href,
        label: navLabel(p),
        href: p.href,
        icon: p.icon,
        meta: p.groupLabel,
        kind: "nav" as const,
      }));

    const vmHits: PaletteItem[] = vms
      .filter((v) => !q || v.name.toLowerCase().includes(q) || v.namespace.includes(q))
      .slice(0, 8)
      .flatMap((v) => {
        const compoundId = `${v.namespace}/${v.id}`;
        const base: PaletteItem[] = [
          {
            id: `vm-${v.id}`,
            label: `${v.namespace}/${v.name}`,
            href: `/vms/${encodeURIComponent(v.namespace)}/${encodeURIComponent(v.id)}`,
            icon: Server,
            meta: v.status,
            kind: "vm",
            vmId: compoundId,
          },
        ];
        if (canWriteVm && v.status === "stopped") {
          base.push({
            id: `start-${v.id}`,
            label: `Start ${v.name}`,
            icon: Play,
            kind: "action",
            vmId: compoundId,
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
              vmId: compoundId,
              action: "stop",
            },
            {
              id: `console-${v.id}`,
              label: `Console: ${v.name}`,
              href: `/vms/${encodeURIComponent(v.namespace)}/${encodeURIComponent(v.id)}`,
              icon: Monitor,
              kind: "action",
              action: "console",
            },
          );
        }
        return base;
      });

    const clusterHits: PaletteItem[] = clusters
      .filter((c) => !q || c.name.toLowerCase().includes(q))
      .filter((c) => c.id !== selectedClusterId)
      .map((c) => ({
        id: `cluster-${c.id}`,
        label: `Switch to ${c.name}`,
        icon: Cloud,
        meta: "cluster",
        kind: "cluster" as const,
        clusterId: c.id,
      }));

    const namespaceHits: PaletteItem[] = namespaces
      .filter((n) => q && n.toLowerCase().includes(q))
      .slice(0, 6)
      .map((n) => ({
        id: `ns-${n}`,
        label: n,
        href: `/vms?namespace=${encodeURIComponent(n)}`,
        icon: FolderOpen,
        meta: "namespace",
        kind: "namespace" as const,
      }));

    const volumeHits: PaletteItem[] = volumes
      .filter((v) => q && (v.name.toLowerCase().includes(q) || v.namespace.includes(q)))
      .slice(0, 6)
      .map((v) => ({
        id: `vol-${v.namespace}-${v.name}`,
        label: `${v.namespace}/${v.name}`,
        href: "/storage",
        icon: HardDrive,
        meta: v.storage_class,
        kind: "storage" as const,
      }));

    const networkHits: PaletteItem[] = networks
      .filter((n) => q && (n.name.toLowerCase().includes(q) || n.namespace.includes(q)))
      .slice(0, 6)
      .map((n) => ({
        id: `net-${n.namespace}-${n.name}`,
        label: `${n.namespace}/${n.name}`,
        href: "/networks",
        icon: Network,
        meta: n.network_type,
        kind: "network" as const,
      }));

    const backupHits: PaletteItem[] = backups
      .filter((b) => q && b.name.toLowerCase().includes(q))
      .slice(0, 6)
      .map((b) => ({
        id: `backup-${b.id}`,
        label: b.name,
        href: "/platform/backups",
        icon: Camera,
        meta: "backup policy",
        kind: "backup" as const,
      }));

    return [
      ...pageHits,
      ...vmHits,
      ...clusterHits,
      ...namespaceHits,
      ...volumeHits,
      ...networkHits,
      ...backupHits,
    ];
  }, [
    query,
    vms,
    canWriteVm,
    clusters,
    selectedClusterId,
    namespaces,
    volumes,
    networks,
    backups,
    navFlatItems,
    navLabel,
  ]);

  const run = useCallback(
    async (item: PaletteItem) => {
      if (item.kind === "cluster") {
        setSelectedClusterId(item.clusterId ?? null);
        addToast(`Switched to ${item.label.replace(/^Switch to /, "")}`, "success");
        setSpotlightOpen(false);
        setQuery("");
        return;
      }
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
            setSpotlightOpen(false);
            return;
          }
          useVmStore.getState().fetchVms(undefined, true);
        } catch {
          addToast("Action failed", "error");
        }
        setSpotlightOpen(false);
        setQuery("");
        return;
      }
      if (item.href) {
        navigate(item.href);
        setSpotlightOpen(false);
        setQuery("");
      }
    },
    [navigate, addToast, setSpotlightOpen, setSelectedClusterId],
  );

  return (
    <>
      <button
        type="button"
        onClick={openSpotlight}
        className="hidden md:flex items-center gap-2 px-3 py-1.5 text-xs text-slate-500 surface-panel rounded-xl interactive-lift hover:border-aether/30 transition-colors"
        title="Command palette (⌘K)"
      >
        <Search className="h-3.5 w-3.5" />
        <span>Search</span>
        <kbd className="font-mono text-[10px] text-slate-600">⌘K</kbd>
      </button>

      {spotlightOpen && (
        <div
          className="fixed inset-0 z-[100] flex items-start justify-center pt-[12vh] px-4 bg-black/70"
          role="dialog"
          aria-modal="true"
          onClick={() => setSpotlightOpen(false)}
        >
          <div
            ref={panelRef}
            className="w-full max-w-lg nav-dropdown-surface rounded-xl shadow-2xl overflow-hidden"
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
                        className="w-full flex items-center gap-3 px-4 py-2.5 text-left hover:bg-slate-700/50"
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
      )}
    </>
  );
}
