// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef, useState } from "react";
import { Check, Moon, Sun } from "lucide-react";
import { THEME_OPTIONS, useThemeStore, type ThemeId } from "@/stores/theme";

export default function ThemePicker() {
  const theme = useThemeStore((s) => s.theme);
  const setTheme = useThemeStore((s) => s.setTheme);
  const [open, setOpen] = useState(false);
  const [coords, setCoords] = useState({ top: 0, right: 0 });
  const rootRef = useRef<HTMLDivElement>(null);
  const btnRef = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    const onDoc = (e: MouseEvent) => {
      if (!rootRef.current?.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener("mousedown", onDoc);
    return () => document.removeEventListener("mousedown", onDoc);
  }, []);

  const current = THEME_OPTIONS.find((t) => t.id === theme);

  const toggleOpen = () => {
    if (!open && btnRef.current) {
      const rect = btnRef.current.getBoundingClientRect();
      setCoords({ top: rect.bottom + 8, right: window.innerWidth - rect.right });
    }
    setOpen((v) => !v);
  };

  return (
    <div ref={rootRef} className="relative">
      <button
        ref={btnRef}
        type="button"
        onClick={toggleOpen}
        className="ed-nav-icon"
        title={`Appearance: ${current?.label ?? theme}`}
        aria-label="Choose appearance"
      >
        {theme === "dark" ? <Moon className="w-4 h-4" /> : <Sun className="w-4 h-4" />}
      </button>
      {open && (
        <div
          style={{ position: "fixed", top: coords.top, right: coords.right }}
          className="w-52 nav-dropdown-surface rounded-xl p-2 z-[60]"
        >
          <p className="px-2 py-1 text-xs text-[var(--ed-ink-tertiary)]">Appearance</p>
          {THEME_OPTIONS.map((opt) => (
            <button
              key={opt.id}
              type="button"
              onClick={() => {
                setTheme(opt.id);
                setOpen(false);
              }}
              className={`flex w-full items-start gap-2 px-2 py-2 rounded-lg text-left text-sm transition-colors ${
                theme === opt.id
                  ? "bg-[color-mix(in_srgb,var(--ed-accent)_12%,transparent)] text-[var(--ed-accent)]"
                  : "text-[var(--ed-ink-secondary)] hover:bg-[var(--ed-hairline)]"
              }`}
            >
              <span className="flex-1 min-w-0">
                <span className="flex items-center gap-1 font-medium text-[var(--ed-ink)]">
                  {opt.label}
                  {theme === opt.id && <Check className="h-3.5 w-3.5" />}
                </span>
                <span className="block text-xs text-[var(--ed-ink-tertiary)]">{opt.description}</span>
              </span>
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

// eslint-disable-next-line react-refresh/only-export-components
export function themeSwatchClass(id: ThemeId): string {
  return id === "dark" ? "bg-[#1d1d1f]" : "bg-[#f5f5f7]";
}
