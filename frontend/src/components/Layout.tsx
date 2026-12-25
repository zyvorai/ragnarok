// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { Outlet, NavLink, useNavigate } from "react-router-dom";
import { LogOut, Moon, Sun } from "lucide-react";
import { performLogout } from "@/auth/session";
import SessionExpiryBanner from "@/components/auth/SessionExpiryBanner";
import SessionFocusRefresh from "@/components/auth/SessionFocusRefresh";
import { getMyPermissions } from "@/services/api";
import { useAuthStore } from "@/stores/auth";
import { useThemeStore } from "@/stores/theme";
import { usePermissions } from "@/hooks/usePermissions";
import { routePermission } from "@/utils/navPermissions";

const NAV = [
  { key: "nav.dashboard", href: "/" },
  { key: "nav.workloads", href: "/workloads" },
  { key: "nav.pools", href: "/pools" },
  { key: "nav.activity", href: "/activity" },
  { key: "nav.users", href: "/users" },
  { key: "nav.roles", href: "/roles" },
  { key: "nav.settings", href: "/settings" },
];

export default function Layout() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { can } = usePermissions();
  const theme = useThemeStore((s) => s.theme);
  const cycleTheme = useThemeStore((s) => s.cycleTheme);
  const isAuthenticated = useAuthStore((s) => s.isAuthenticated);
  const setPermissions = useAuthStore((s) => s.setPermissions);
  const setAllowedNamespaces = useAuthStore((s) => s.setAllowedNamespaces);

  useEffect(() => {
    if (!isAuthenticated) return;
    getMyPermissions()
      .then((p) => {
        setPermissions(p.permissions ?? []);
        setAllowedNamespaces(p.allowed_namespaces ?? []);
      })
      .catch(() => undefined);
  }, [isAuthenticated, setPermissions, setAllowedNamespaces]);

  const links = NAV.filter((item) => {
    const needed = routePermission(item.href);
    return needed === null || can(needed);
  });

  return (
    <div className="min-h-screen flex flex-col bg-(--ed-bg) text-(--ed-ink)">
      <header className="sticky top-0 z-30 border-b border-(--ed-hairline) bg-(--ed-bg-elevated)">
        <div className="mx-auto flex max-w-280 flex-wrap items-center gap-x-5 gap-y-2 px-4 py-2">
          <NavLink to="/" aria-label="Ragnarok home">
            <img src="/zyvor-logo.png" alt="" className="h-6 w-auto" />
          </NavLink>
          <nav className="flex flex-1 flex-wrap gap-x-4 gap-y-1" aria-label="Primary">
            {links.map((item) => (
              <NavLink
                key={item.href}
                to={item.href}
                end={item.href === "/"}
                className={({ isActive }) =>
                  `text-sm ${isActive ? "text-(--ed-accent)" : "text-(--ed-ink)"}`
                }
              >
                {t(item.key)}
              </NavLink>
            ))}
          </nav>
          <button
            type="button"
            onClick={cycleTheme}
            aria-label={theme === "dark" ? "Use light theme" : "Use dark theme"}
          >
            {theme === "dark" ? <Sun className="h-4 w-4" /> : <Moon className="h-4 w-4" />}
          </button>
          <button
            type="button"
            aria-label="Sign out"
            title="Sign out"
            onClick={() => {
              performLogout();
              // ProtectedRoute redirects as soon as the session is cleared; navigate after
              // that so the sign-in page says "signed out".
              setTimeout(() => navigate("/login", { replace: true, state: { reason: "signed_out" } }));
            }}
          >
            <LogOut className="h-4 w-4" />
          </button>
        </div>
      </header>

      <SessionFocusRefresh />
      <SessionExpiryBanner />

      <main className="flex-1 ed-page">
        <Outlet />
      </main>
    </div>
  );
}
