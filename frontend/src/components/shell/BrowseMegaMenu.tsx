// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useMemo, useState } from "react";
import { Link } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { Pin, X } from "lucide-react";
import { navGroups } from "@/utils/navGroups";
import { usePermissions } from "@/hooks/usePermissions";
import { navItemAllowed } from "@/utils/navPermissions";
import { useShellUi } from "@/contexts/ShellUiContext";
import { useFinderStore } from "@/stores/finder";

export default function BrowseMegaMenu() {
  const { browseOpen, setBrowseOpen } = useShellUi();
  const [filter, setFilter] = useState("");
  const { t } = useTranslation();
  const { can } = usePermissions();
  const togglePinned = useFinderStore((s) => s.togglePinned);
  const pinned = useFinderStore((s) => s.pinned);

  const q = filter.trim().toLowerCase();

  const filteredGroups = useMemo(() => {
    return navGroups
      .map((group) => ({
        ...group,
        items: group.items.filter((item) => {
          if (!navItemAllowed(item.href, can)) return false;
          if (!q) return true;
          const label = item.i18nKey ? t(item.i18nKey) : item.name;
          return (
            label.toLowerCase().includes(q) ||
            item.href.toLowerCase().includes(q) ||
            group.label.toLowerCase().includes(q)
          );
        }),
      }))
      .filter((g) => g.items.length > 0);
  }, [can, q, t]);

  if (!browseOpen) return null;

  return (
    <>
      <div className="browse-backdrop" onClick={() => setBrowseOpen(false)} aria-hidden />
      <div className="browse-mega-panel" role="navigation" aria-label="Browse all pages">
        <div className="browse-mega-header">
          <span className="font-semibold text-slate-200">All pages</span>
          <input
            type="search"
            className="browse-filter-input"
            placeholder="Filter pages…"
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
            autoFocus
          />
          <button
            type="button"
            onClick={() => setBrowseOpen(false)}
            className="btn-secondary !px-2 !py-1.5"
            aria-label="Close browse menu"
          >
            <X className="h-4 w-4" />
          </button>
        </div>
        <div className="browse-mega-grid">
          {filteredGroups.map((group) => (
            <div key={group.label}>
              <div className="browse-group-title">{group.label}</div>
              <div className="space-y-0.5">
                {group.items.map((item) => {
                  const Icon = item.icon;
                  const label = item.i18nKey ? t(item.i18nKey) : item.name;
                  const isPinned = pinned.includes(item.href);
                  return (
                    <div key={item.href} className="flex items-center gap-1">
                      <Link
                        to={item.href}
                        className="browse-link flex-1"
                        onClick={() => setBrowseOpen(false)}
                      >
                        <Icon className="h-4 w-4 shrink-0" />
                        <span>{label}</span>
                      </Link>
                      <button
                        type="button"
                        title={isPinned ? "Unpin" : "Pin to finder"}
                        onClick={() => togglePinned(item.href)}
                        className="p-1 rounded text-slate-500 hover:text-slate-200"
                      >
                        <Pin className={`h-3.5 w-3.5 ${isPinned ? "text-primary-400" : ""}`} />
                      </button>
                    </div>
                  );
                })}
              </div>
            </div>
          ))}
        </div>
      </div>
    </>
  );
}
