// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Link, useLocation } from "react-router-dom";
import { ChevronRight, Home } from "lucide-react";
import { findNavGroup } from "@/utils/navGroups";
import { resolveRouteLabel } from "@/utils/routeLabels";

export default function Breadcrumb() {
  const { pathname } = useLocation();

  if (pathname === "/") return null;

  const segments = pathname.split("/").filter(Boolean);
  const crumbs: { path: string; label: string }[] = [];
  const group = findNavGroup(pathname);

  let cumulative = "";
  for (let i = 0; i < segments.length; i++) {
    cumulative += `/${segments[i]}`;
    crumbs.push({
      path: cumulative,
      label: resolveRouteLabel(cumulative, segments, i),
    });
  }

  if (crumbs.length === 0) return null;

  const showSection =
    group &&
    pathname !== "/" &&
    !(crumbs.length === 1 && crumbs[0].label === group.label);

  return (
    <nav
      aria-label="Breadcrumb"
      className="dash-breadcrumb mb-4 flex flex-wrap items-center gap-1.5 px-3 py-2.5 text-sm"
    >
      <Link to="/" className="flex items-center gap-1 text-slate-400 transition hover:text-white">
        <Home className="h-3.5 w-3.5" />
        <span className="hidden sm:inline">Dashboard</span>
      </Link>

      {showSection && group && (
        <>
          <ChevronRight className="h-3.5 w-3.5 text-slate-600" />
          <Link to={group.href} className="text-slate-400 transition hover:text-white">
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
              <Link to={crumb.path} className="text-slate-400 transition hover:text-white">
                {crumb.label}
              </Link>
            )}
          </span>
        );
      })}
    </nav>
  );
}
