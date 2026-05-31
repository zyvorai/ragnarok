// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Link, useLocation } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { findNavGroup, isNavItemActive } from "@/utils/navGroups";
import { navItemAllowed } from "@/utils/navPermissions";
import { usePermissions } from "@/hooks/usePermissions";

/** Horizontal tabs for sibling pages in the active nav section (Aether tab-chip style). */
export default function SubnavTabs() {
  const { pathname } = useLocation();
  const { t } = useTranslation();
  const { can } = usePermissions();
  const group = findNavGroup(pathname);

  if (!group || pathname === "/") return null;

  const items = group.items.filter((item) => navItemAllowed(item.href, can));
  if (items.length <= 1) return null;

  return (
    <nav aria-label={`${group.label} pages`} className="mb-6 flex flex-wrap gap-2">
      {items.map((item) => {
        const active = isNavItemActive(item.href, pathname);
        const Icon = item.icon;
        const label = item.i18nKey ? t(item.i18nKey) : item.name;
        return (
          <Link
            key={item.href}
            to={item.href}
            className={`tab-chip inline-flex shrink-0 items-center gap-2 no-underline ${active ? "tab-chip-active" : ""}`}
          >
            <Icon className="h-4 w-4 shrink-0" />
            <span className="whitespace-nowrap">{label}</span>
          </Link>
        );
      })}
    </nav>
  );
}
