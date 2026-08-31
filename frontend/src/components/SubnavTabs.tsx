// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Link, useLocation } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { findNavGroup, isNavItemActive } from "@/utils/navGroups";
import { navItemAllowed } from "@/utils/navPermissions";
import { usePermissions } from "@/hooks/usePermissions";

/** AirPods localnav for sibling pages in the active nav section. */
export default function SubnavTabs() {
  const { pathname } = useLocation();
  const { t } = useTranslation();
  const { can } = usePermissions();
  const group = findNavGroup(pathname);

  if (!group || pathname === "/") return null;

  const items = group.items.filter((item) => navItemAllowed(item.href, can));
  if (items.length <= 1) return null;

  return (
    <nav className="ed-product-subnav" aria-label={`${group.label} pages`}>
      <div className="ed-product-subnav-inner">
        <span className="ed-product-subnav-brand">{group.label}</span>
        <div className="ed-product-subnav-links">
          {items.map((item) => {
            const active = isNavItemActive(item.href, pathname);
            const label = item.i18nKey ? t(item.i18nKey) : item.name;
            return (
              <Link
                key={item.href}
                to={item.href}
                className="ed-product-subnav-link"
                aria-current={active ? "page" : undefined}
              >
                {label}
              </Link>
            );
          })}
        </div>
      </div>
    </nav>
  );
}
