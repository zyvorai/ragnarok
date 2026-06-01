// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Link, useLocation } from "react-router-dom";
import { ChevronRight, Home } from "lucide-react";
import { findNavGroup } from "@/utils/navGroups";
import { resolveRouteLabel, resolvePageTitle } from "@/utils/routeLabels";
import { useClusterStore } from "@/stores/cluster";
import { useAuthStore } from "@/stores/auth";
import ConnectionStatus from "@/components/ConnectionStatus";

type Props = {
  clusters: { id: string; name: string }[];
};

export default function PageContextBar({ clusters }: Props) {
  const { pathname } = useLocation();
  const group = findNavGroup(pathname);
  const selectedClusterId = useClusterStore((s) => s.selectedClusterId);
  const allowedNamespaces = useAuthStore((s) => s.allowedNamespaces);

  if (pathname === "/") return null;

  const segments = pathname.split("/").filter(Boolean);
  const crumbs: { path: string; label: string }[] = [];
  let cumulative = "";
  for (let i = 0; i < segments.length; i++) {
    cumulative += `/${segments[i]}`;
    crumbs.push({
      path: cumulative,
      label: resolveRouteLabel(cumulative, segments, i),
    });
  }

  const clusterName =
    clusters.find((c) => c.id === selectedClusterId)?.name ?? "Default cluster";

  const sectionClass = group ? `section-${group.sectionId}` : "";

  return (
    <div className={`page-context-bar ${sectionClass}`}>
      <div className="page-context-inner">
        <div className="min-w-0">
          {group && <p className="context-kicker">{group.label}</p>}
          <nav aria-label="Breadcrumb" className="flex flex-wrap items-center gap-1.5 mt-1 text-sm">
            <Link to="/" className="text-slate-400 hover:text-white flex items-center gap-1">
              <Home className="h-3.5 w-3.5" />
              <span className="hidden sm:inline">Dashboard</span>
            </Link>
            {group && pathname !== "/" && (
              <>
                <ChevronRight className="h-3.5 w-3.5 text-slate-600" />
                <Link to={group.href} className="text-slate-400 hover:text-white">
                  {group.label}
                </Link>
              </>
            )}
            {crumbs.map((crumb, i) => {
              const isLast = i === crumbs.length - 1;
              return (
                <span key={crumb.path} className="flex items-center gap-1.5">
                  <ChevronRight className="h-3.5 w-3.5 text-slate-600" />
                  {isLast ? (
                    <span className="font-medium text-white">{crumb.label}</span>
                  ) : (
                    <Link to={crumb.path} className="text-slate-400 hover:text-white">
                      {crumb.label}
                    </Link>
                  )}
                </span>
              );
            })}
          </nav>
          <p className="context-breadcrumb-line sr-only">{resolvePageTitle(pathname)}</p>
        </div>
        <div className="context-chips">
          <span className="context-chip">{clusterName}</span>
          {allowedNamespaces.length > 0 && (
            <span className="context-chip">
              {allowedNamespaces.length} namespace{allowedNamespaces.length === 1 ? "" : "s"}
            </span>
          )}
          <span className="context-chip inline-flex items-center gap-1.5">
            <ConnectionStatus />
          </span>
        </div>
      </div>
    </div>
  );
}
