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

type HelpMenuProps = {
  onOpenShortcuts: () => void;
  onOpenAbout?: () => void;
};

export default function HelpMenu({ onOpenShortcuts, onOpenAbout }: HelpMenuProps) {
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

  const toggleOpen = () => {
    if (!open && btnRef.current) {
      const rect = btnRef.current.getBoundingClientRect();
      setCoords({ top: rect.bottom + 8, right: window.innerWidth - rect.right });
    }
    setOpen((v) => !v);
  };

  const itemClass =
    "text-[var(--ed-ink)] hover:bg-[var(--ed-hairline)]";

  return (
    <div ref={rootRef} className="relative shrink-0">
      <button
        ref={btnRef}
        type="button"
        onClick={toggleOpen}
        className="ed-nav-icon"
        title="Help"
        aria-label="Help menu"
        aria-expanded={open}
      >
        <CircleHelp className="w-4 h-4" />
      </button>
      {open && (
        <div
          style={{ position: "fixed", top: coords.top, right: coords.right }}
          className="w-56 rounded-xl py-2 z-[60] animate-fade-in nav-dropdown-surface"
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
            <kbd className="ml-auto text-[10px] px-1 py-0.5 rounded font-mono bg-[var(--ed-hairline)] text-[var(--ed-ink-tertiary)]">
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
            className="flex w-full items-center gap-2 px-3 py-2 text-sm text-[var(--ed-accent)] no-underline"
          >
            <ExternalLink className="w-4 h-4 shrink-0" aria-hidden />
            zyvor.dev · © 2026
          </a>
        </div>
      )}
    </div>
  );
}
