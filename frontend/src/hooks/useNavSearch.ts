// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { navGroups, allNavItems, type NavGroup } from "@/utils/navGroups";
import { usePermissions } from "@/hooks/usePermissions";
import { navItemAllowed } from "@/utils/navPermissions";

/**
 * Single source of truth for "filter the nav by a query string" -- both
 * BrowseMegaMenu (grouped, for browsing) and CommandPalette (flat, for
 * jumping) used to run near-identical filters over navGroups
 * independently. Presentation stays separate (mega-panel grid vs.
 * spotlight list is a real UX difference); only the matching logic is
 * shared here.
 */
export function useNavSearch(query: string) {
  const { t } = useTranslation();
  const { can } = usePermissions();
  const q = query.trim().toLowerCase();

  const label = (item: { name: string; i18nKey?: string }) => (item.i18nKey ? t(item.i18nKey) : item.name);

  const groups = useMemo((): NavGroup[] => {
    return navGroups
      .map((group) => ({
        ...group,
        items: group.items.filter((item) => {
          if (!navItemAllowed(item.href, can)) return false;
          if (!q) return true;
          return (
            label(item).toLowerCase().includes(q) ||
            item.href.toLowerCase().includes(q) ||
            group.label.toLowerCase().includes(q)
          );
        }),
      }))
      .filter((g) => g.items.length > 0);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [q, can, t]);

  const flatItems = useMemo(() => {
    return allNavItems().filter((item) => {
      if (!navItemAllowed(item.href, can)) return false;
      if (!q) return true;
      return (
        label(item).toLowerCase().includes(q) ||
        item.href.toLowerCase().includes(q) ||
        item.groupLabel.toLowerCase().includes(q)
      );
    });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [q, can, t]);

  return { groups, flatItems, label };
}
