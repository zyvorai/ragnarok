// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect } from "react";
import { ExternalLink, X } from "lucide-react";
import {
  ZYVOR_CONTACT_URL,
  ZYVOR_DOCS_URL,
  ZYVOR_URL,
} from "@/components/ZyvorBrand";
import { APP_NAME, APP_VERSION } from "@/utils/appInfo";

type AboutDialogProps = {
  open: boolean;
  onClose: () => void;
};

export default function AboutDialog({ open, onClose }: AboutDialogProps) {
  useEffect(() => {
    if (!open) return;
    const handleKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    document.addEventListener("keydown", handleKey);
    return () => document.removeEventListener("keydown", handleKey);
  }, [open, onClose]);

  if (!open) return null;

  return (
    <div
      className="fixed inset-0 z-[70] flex items-center justify-center bg-black/60 backdrop-blur-sm p-4"
      onClick={onClose}
      role="dialog"
      aria-modal="true"
      aria-labelledby="about-dialog-title"
    >
      <div
        className="dash-card rounded-2xl shadow-2xl w-full max-w-md animate-fade-in overflow-hidden"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center justify-between px-4 py-3 border-b border-primary-700/20">
          <div className="overview-section-header mb-0">
            <p className="section-label">About</p>
            <h3 id="about-dialog-title" className="section-title !mt-0 !text-sm">
              {APP_NAME}
            </h3>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="p-1 text-slate-400 hover:text-white transition-colors rounded-lg hover:bg-slate-800"
            aria-label="Close"
          >
            <X className="h-4 w-4" />
          </button>
        </div>
        <div className="p-5 space-y-4">
          <div>
            <p className="text-lg font-bold text-gradient">{APP_NAME}</p>
            <p className="text-sm text-slate-400 mt-0.5">Version {APP_VERSION}</p>
          </div>
          <p className="text-sm text-slate-300 leading-relaxed">
            Virtual machine management and platform operations for the Zyvor suite.
            Proprietary software — see LICENSE in the repository.
          </p>
          <div className="flex flex-col gap-2 text-sm">
            <a
              href={ZYVOR_DOCS_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex items-center gap-2 text-primary-400 hover:text-primary-300 no-underline"
            >
              Documentation
              <ExternalLink className="w-3.5 h-3.5 opacity-70" aria-hidden />
            </a>
            <a
              href={ZYVOR_CONTACT_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex items-center gap-2 text-primary-400 hover:text-primary-300 no-underline"
            >
              Contact support
              <ExternalLink className="w-3.5 h-3.5 opacity-70" aria-hidden />
            </a>
            <a
              href={ZYVOR_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex items-center gap-2 text-orange-400 hover:text-orange-300 no-underline"
            >
              zyvor.dev · © 2026
              <ExternalLink className="w-3.5 h-3.5 opacity-70" aria-hidden />
            </a>
          </div>
        </div>
      </div>
    </div>
  );
}
