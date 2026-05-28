// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Link } from "react-router-dom";
import type { ReactNode } from "react";
import type { ThemeId } from "@/stores/theme";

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
      className={`flex items-center gap-2 px-3 py-2 rounded-lg transition-all duration-200 text-sm font-medium no-underline ${
        isActive
          ? "bg-blue-600/90 text-white shadow-lg shadow-blue-600/20"
          : "text-slate-300 hover:bg-slate-700/60 hover:text-white"
      } ${className}`}
    >
      {children}
    </Link>
  );
}

export function navGroupButtonClass(isActive: boolean, theme: ThemeId): string {
  if (theme === "steel") {
    return `flex items-center gap-1.5 px-2 py-2 text-sm font-medium border-0 bg-transparent cursor-pointer rounded-lg transition-colors ${
      isActive ? "text-[#eef3f8]" : "text-[#9aa8b8] hover:text-white"
    }`;
  }
  if (theme === "aurora") {
    return `flex items-center gap-1.5 px-2 py-2 text-sm font-medium border-0 bg-transparent cursor-pointer rounded-lg transition-colors ${
      isActive ? "text-[#f5f3ff]" : "text-[#a89ec8] hover:text-[#f5f3ff]"
    }`;
  }
  return `flex items-center gap-1.5 px-3 py-2 rounded-lg text-sm font-medium transition-colors ${
    isActive ? "text-blue-400" : "text-slate-400 hover:text-slate-200 hover:bg-slate-700/50"
  }`;
}

export function navDropdownPanelClass(theme: ThemeId): string {
  if (theme === "steel") {
    return "nav-steel-dropdown border border-[rgba(140,160,190,0.18)] rounded-xl shadow-2xl p-2";
  }
  if (theme === "aurora") {
    return "nav-aurora-dropdown rounded-xl shadow-2xl p-2";
  }
  return "card-surface rounded-xl shadow-2xl p-2";
}

export function createVmButtonClass(theme: ThemeId): string {
  const base =
    "hidden sm:flex items-center gap-1.5 px-3 py-1.5 text-white text-sm rounded-xl transition-all font-medium shrink-0";
  if (theme === "steel") {
    return `${base} bg-gradient-to-r from-[#5d90f7] to-[#3d6fd0] shadow-lg shadow-black/30 hover:brightness-110`;
  }
  if (theme === "aurora") {
    return `${base} bg-gradient-to-r from-cyan-500 via-violet-600 to-fuchsia-600 shadow-lg shadow-violet-500/25 hover:brightness-110`;
  }
  return `${base} bg-gradient-to-r from-blue-600 to-blue-700 hover:from-blue-500 hover:to-blue-600 shadow-lg shadow-blue-600/20`;
}
