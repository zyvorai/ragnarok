// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef, useState } from "react";
import { Check, Palette } from "lucide-react";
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
        className="nav-icon-glass h-8 w-8 rounded-lg border border-[#1F2937] hover:border-primary-500/30 flex items-center justify-center transition-colors text-slate-400 hover:text-slate-200"
        title={`Theme: ${current?.label ?? theme}`}
        aria-label="Choose theme"
      >
        <Palette className="w-4 h-4" />
      </button>
      {open && (
        <div
          style={{ position: "fixed", top: coords.top, right: coords.right }}
          className="w-56 nav-dropdown-surface rounded-xl shadow-2xl p-2 z-[60]"
        >
          <p className="px-2 py-1 text-[10px] uppercase tracking-wider text-slate-500 font-semibold">
            Appearance
          </p>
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
                  ? "bg-primary-600/20 text-primary-400"
                  : "text-slate-300 hover:bg-slate-700/50"
              }`}
            >
              <span
                className={`mt-0.5 h-4 w-4 shrink-0 rounded-full border border-primary-700/40 ${themeSwatchClass(opt.id)}`}
              />
              <span className="flex-1 min-w-0">
                <span className="flex items-center gap-1 font-medium">
                  {opt.label}
                  {theme === opt.id && <Check className="h-3.5 w-3.5" />}
                </span>
                <span className="block text-xs text-slate-500">{opt.description}</span>
              </span>
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

// eslint-disable-next-line react-refresh/only-export-components -- module also exports the ThemePicker component; not worth splitting for HMR granularity.
export function themeSwatchClass(id: ThemeId): string {
  switch (id) {
    case "aurora":
      return "bg-violet-500";
    case "steel":
      return "bg-[#5d90f7]";
    case "classic":
      return "bg-zinc-400";
    case "tahoe":
      return "bg-[#4F3FD6]";
    default:
      return "bg-blue-600";
  }
}
