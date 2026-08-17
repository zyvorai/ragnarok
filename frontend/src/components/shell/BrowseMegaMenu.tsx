// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState } from "react";
import { Link } from "react-router-dom";
import { Pin, X } from "lucide-react";
import { useShellUi } from "@/contexts/ShellUiContext";
import { useFinderStore } from "@/stores/finder";
import { useNavSearch } from "@/hooks/useNavSearch";

export default function BrowseMegaMenu() {
  const { browseOpen, setBrowseOpen } = useShellUi();
  const [filter, setFilter] = useState("");
  const togglePinned = useFinderStore((s) => s.togglePinned);
  const pinned = useFinderStore((s) => s.pinned);
  const { groups: filteredGroups, label } = useNavSearch(filter);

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
                  const isPinned = pinned.includes(item.href);
                  return (
                    <div key={item.href} className="flex items-center gap-1">
                      <Link
                        to={item.href}
                        className="browse-link flex-1"
                        onClick={() => setBrowseOpen(false)}
                      >
                        <Icon className="h-4 w-4 shrink-0" />
                        <span>{label(item)}</span>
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
