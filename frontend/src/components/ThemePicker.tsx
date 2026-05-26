// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef, useState } from "react";
import { Check, Moon, Palette } from "lucide-react";
import { THEME_OPTIONS, useThemeStore, type ThemeId } from "@/stores/theme";

export default function ThemePicker() {
  const theme = useThemeStore((s) => s.theme);
  const setTheme = useThemeStore((s) => s.setTheme);
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const onDoc = (e: MouseEvent) => {
      if (!rootRef.current?.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener("mousedown", onDoc);
    return () => document.removeEventListener("mousedown", onDoc);
  }, []);

  const current = THEME_OPTIONS.find((t) => t.id === theme);

  return (
    <div ref={rootRef} className="relative">
      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        className="h-8 w-8 rounded-lg hover:bg-surface-50 flex items-center justify-center transition-colors text-slate-400 hover:text-slate-200"
        title={`Theme: ${current?.label ?? theme}`}
        aria-label="Choose theme"
      >
        {theme === "light" ? <Moon className="w-4 h-4" /> : <Palette className="w-4 h-4" />}
      </button>
      {open && (
        <div className="absolute right-0 top-full mt-2 w-56 bg-surface-100 border border-primary-700/30 rounded-xl shadow-2xl p-2 z-[60]">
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
                  : "text-slate-300 hover:bg-surface-50"
              }`}
            >
              <span
                className="mt-0.5 h-4 w-4 shrink-0 rounded-full border border-primary-700/40"
                style={{
                  background:
                    opt.id === "aurora"
                      ? "linear-gradient(135deg,#34d399,#22d3ee,#a78bfa)"
                      : opt.id === "obsidian"
                        ? "#0a0e18"
                        : opt.id === "midnight"
                          ? "#060708"
                          : opt.id === "light"
                            ? "#f8fafc"
                            : "#16181f",
                }}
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

export function themeSwatchClass(id: ThemeId): string {
  switch (id) {
    case "aurora":
      return "bg-gradient-to-br from-emerald-400 via-cyan-400 to-violet-400";
    case "obsidian":
      return "bg-[#0a0e18]";
    case "midnight":
      return "bg-[#060708]";
    case "light":
      return "bg-slate-100";
    default:
      return "bg-surface-300";
  }
}
