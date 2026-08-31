// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Link } from "react-router-dom";
import type { ReactNode } from "react";
import type { ThemeId } from "@/stores/theme";
import { dropdownItemClass } from "@/utils/themeSurface";

// eslint-disable-next-line react-refresh/only-export-components
export { navGroupButtonClass, dropdownSurfaceClass as navDropdownPanelClass } from "@/utils/themeSurface";

interface NavLinkProps {
  to: string;
  isActive: boolean;
  theme: ThemeId;
  onClick?: () => void;
  children: ReactNode;
  className?: string;
}

/** Editorial nav link. */
export default function NavLink({
  to,
  isActive,
  theme,
  onClick,
  children,
  className = "",
}: NavLinkProps) {
  return (
    <Link
      to={to}
      onClick={onClick}
      className={`flex items-center gap-2 px-3 py-2 text-sm font-medium no-underline rounded-lg transition-colors ${
        isActive
          ? "text-[var(--ed-accent)] bg-[color-mix(in_srgb,var(--ed-accent)_10%,transparent)]"
          : "text-[var(--ed-ink-secondary)] hover:text-[var(--ed-ink)] hover:bg-[var(--ed-hairline)]"
      } ${className}`}
      data-theme={theme}
    >
      {children}
    </Link>
  );
}

// eslint-disable-next-line react-refresh/only-export-components
export function navDropdownItemClass(active: boolean, theme: ThemeId): string {
  return `flex w-full items-center gap-2 rounded-lg px-3 py-2 text-sm no-underline transition-colors ${dropdownItemClass(active, theme)}`;
}

// eslint-disable-next-line react-refresh/only-export-components
export function createVmButtonClass(_theme: ThemeId): string {
  return "ed-btn-primary !text-sm !py-1.5 !px-3";
}
