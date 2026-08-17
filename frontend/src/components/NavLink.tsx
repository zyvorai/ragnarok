// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Link } from "react-router-dom";
import type { ReactNode } from "react";
import type { ThemeId } from "@/stores/theme";
import { dropdownItemClass } from "@/utils/themeSurface";

// eslint-disable-next-line react-refresh/only-export-components -- module also exports the NavLink component; not worth splitting for HMR granularity.
export { navGroupButtonClass, dropdownSurfaceClass as navDropdownPanelClass } from "@/utils/themeSurface";

interface NavLinkProps {
  to: string;
  isActive: boolean;
  theme: ThemeId;
  onClick?: () => void;
  children: ReactNode;
  className?: string;
}

/** Theme-aware nav link — Machina active states (pill / steel underline / aurora gradient). */
export default function NavLink({
  to,
  isActive,
  theme,
  onClick,
  children,
  className = "",
}: NavLinkProps) {
  if (theme === "steel") {
    return (
      <Link
        to={to}
        onClick={onClick}
        className={`nav-steel-link flex items-center gap-2 px-2 py-2 text-sm font-medium no-underline transition-colors duration-200 ${
          isActive ? "nav-steel-link-active" : "text-[#9aa8b8] hover:text-white"
        } ${className}`}
      >
        {children}
      </Link>
    );
  }

  if (theme === "aurora") {
    return (
      <Link
        to={to}
        onClick={onClick}
        className={`nav-aurora-link flex items-center gap-2 px-2 py-2 text-sm font-medium no-underline transition-colors duration-200 ${
          isActive ? "nav-aurora-link-active" : "text-[#a89ec8] hover:text-[#f5f3ff]"
        } ${className}`}
      >
        {children}
      </Link>
    );
  }

  return (
    <Link
      to={to}
      onClick={onClick}
      className={`nav-pill flex items-center gap-2 px-3 py-2 text-sm font-medium no-underline rounded-xl transition-all ${
        isActive ? "nav-pill-active" : ""
      } ${className}`}
    >
      {children}
    </Link>
  );
}

// eslint-disable-next-line react-refresh/only-export-components -- module also exports the NavLink component; not worth splitting for HMR granularity.
export function navDropdownItemClass(active: boolean, theme: ThemeId): string {
  return `flex w-full items-center gap-2 rounded-lg px-3 py-2 text-sm no-underline transition-colors ${dropdownItemClass(active, theme)}`;
}

// eslint-disable-next-line react-refresh/only-export-components -- module also exports the NavLink component; not worth splitting for HMR granularity.
export function createVmButtonClass(_theme: ThemeId): string {
  return "hidden sm:flex items-center gap-1.5 px-3 py-1.5 text-sm rounded-xl transition-all font-medium shrink-0 btn-primary";
}
