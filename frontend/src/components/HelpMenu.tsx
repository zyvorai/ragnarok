// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef, useState } from "react";
import {
  BookOpen,
  CircleHelp,
  ExternalLink,
  Info,
  Keyboard,
} from "lucide-react";
import {
  ZYVOR_CONTACT_URL,
  ZYVOR_DOCS_URL,
  ZYVOR_URL,
} from "@/components/ZyvorBrand";
import { useThemeStore } from "@/stores/theme";

type HelpMenuProps = {
  onOpenShortcuts: () => void;
  onOpenAbout?: () => void;
};

export default function HelpMenu({ onOpenShortcuts, onOpenAbout }: HelpMenuProps) {
  const [open, setOpen] = useState(false);
  const [coords, setCoords] = useState({ top: 0, right: 0 });
  const rootRef = useRef<HTMLDivElement>(null);
  const btnRef = useRef<HTMLButtonElement>(null);
  const theme = useThemeStore((s) => s.theme);
  const steel = theme === "steel";
  const aurora = theme === "aurora";

  useEffect(() => {
    const onDoc = (e: MouseEvent) => {
      if (!rootRef.current?.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener("mousedown", onDoc);
    return () => document.removeEventListener("mousedown", onDoc);
  }, []);

  const toggleOpen = () => {
    if (!open && btnRef.current) {
      const rect = btnRef.current.getBoundingClientRect();
      setCoords({ top: rect.bottom + 8, right: window.innerWidth - rect.right });
    }
    setOpen((v) => !v);
  };

  const btnClass = steel
    ? "text-[#9aa8b8] hover:text-white hover:bg-white/5"
    : aurora
      ? "text-[#a89ec8] hover:text-[#f5f3ff] hover:bg-white/5"
      : "text-slate-400 hover:text-white hover:bg-slate-700/60";

  const menuClass = steel
    ? "nav-steel-dropdown border border-[rgba(140,160,190,0.18)] shadow-2xl"
    : aurora
      ? "nav-aurora-dropdown shadow-2xl"
      : "bg-[#11151C] border border-[#1F2937] shadow-lg";

  const itemClass = steel
    ? "text-[#cfd8e3] hover:bg-white/5"
    : aurora
      ? "text-[#e8e4f8] hover:bg-white/5"
      : "text-slate-300 hover:bg-slate-700/60";

  return (
    <div ref={rootRef} className="relative shrink-0">
      <button
        ref={btnRef}
        type="button"
        onClick={toggleOpen}
        className={`nav-icon-glass h-8 w-8 rounded-lg border border-[#1F2937] hover:border-primary-500/30 flex items-center justify-center transition-colors ${btnClass}`}
        title="Help"
        aria-label="Help menu"
        aria-expanded={open}
      >
        <CircleHelp className="w-4 h-4" />
      </button>
      {open && (
        <div
          style={{ position: "fixed", top: coords.top, right: coords.right }}
          className={`w-56 rounded-xl py-2 z-[60] animate-fade-in ${menuClass}`}
          role="menu"
        >
          <button
            type="button"
            role="menuitem"
            onClick={() => {
              setOpen(false);
              onOpenShortcuts();
            }}
            className={`flex w-full items-center gap-2 px-3 py-2 text-sm ${itemClass}`}
          >
            <Keyboard className="w-4 h-4 shrink-0" aria-hidden />
            Keyboard shortcuts
            <kbd
              className={`ml-auto text-[10px] px-1 py-0.5 rounded font-mono ${
                steel ? "bg-black/30 text-[#9aa8b8]" : "bg-slate-700 text-slate-500"
              }`}
            >
              ?
            </kbd>
          </button>
          {onOpenAbout && (
            <button
              type="button"
              role="menuitem"
              onClick={() => {
                setOpen(false);
                onOpenAbout();
              }}
              className={`flex w-full items-center gap-2 px-3 py-2 text-sm ${itemClass}`}
            >
              <Info className="w-4 h-4 shrink-0" aria-hidden />
              About Ragnarok
            </button>
          )}
          <a
            role="menuitem"
            href={ZYVOR_DOCS_URL}
            target="_blank"
            rel="noopener noreferrer"
            onClick={() => setOpen(false)}
            className={`flex w-full items-center gap-2 px-3 py-2 text-sm no-underline ${itemClass}`}
          >
            <BookOpen className="w-4 h-4 shrink-0" aria-hidden />
            Documentation
            <ExternalLink className="w-3 h-3 ml-auto opacity-60" aria-hidden />
          </a>
          <a
            role="menuitem"
            href={ZYVOR_CONTACT_URL}
            target="_blank"
            rel="noopener noreferrer"
            onClick={() => setOpen(false)}
            className={`flex w-full items-center gap-2 px-3 py-2 text-sm no-underline ${itemClass}`}
          >
            <ExternalLink className="w-4 h-4 shrink-0" aria-hidden />
            Contact support
          </a>
          <a
            role="menuitem"
            href={ZYVOR_URL}
            target="_blank"
            rel="noopener noreferrer"
            onClick={() => setOpen(false)}
            className="flex w-full items-center gap-2 px-3 py-2 text-sm text-orange-400 hover:text-orange-300 no-underline"
          >
            <ExternalLink className="w-4 h-4 shrink-0" aria-hidden />
            zyvor.dev · © 2026
          </a>
        </div>
      )}
    </div>
  );
}
