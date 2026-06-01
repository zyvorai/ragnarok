// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { createContext, useCallback, useContext, useMemo, useState, type Dispatch, type ReactNode, type SetStateAction } from "react";

type ShellUiContextValue = {
  browseOpen: boolean;
  setBrowseOpen: Dispatch<SetStateAction<boolean>>;
  copilotOpen: boolean;
  setCopilotOpen: Dispatch<SetStateAction<boolean>>;
  spotlightOpen: boolean;
  setSpotlightOpen: Dispatch<SetStateAction<boolean>>;
  openBrowse: () => void;
  openCopilot: () => void;
  openSpotlight: () => void;
};

const ShellUiContext = createContext<ShellUiContextValue | null>(null);

export function ShellUiProvider({ children }: { children: ReactNode }) {
  const [browseOpen, setBrowseOpen] = useState(false);
  const [copilotOpen, setCopilotOpen] = useState(false);
  const [spotlightOpen, setSpotlightOpen] = useState(false);

  const openBrowse = useCallback(() => {
    setBrowseOpen(true);
    setCopilotOpen(false);
  }, []);

  const openCopilot = useCallback(() => {
    setCopilotOpen(true);
    setBrowseOpen(false);
  }, []);

  const openSpotlight = useCallback(() => {
    setSpotlightOpen(true);
    setBrowseOpen(false);
  }, []);

  const value = useMemo(
    () => ({
      browseOpen,
      setBrowseOpen,
      copilotOpen,
      setCopilotOpen,
      spotlightOpen,
      setSpotlightOpen,
      openBrowse,
      openCopilot,
      openSpotlight,
    }),
    [browseOpen, copilotOpen, spotlightOpen, openBrowse, openCopilot, openSpotlight],
  );

  return <ShellUiContext.Provider value={value}>{children}</ShellUiContext.Provider>;
}

export function useShellUi() {
  const ctx = useContext(ShellUiContext);
  if (!ctx) throw new Error("useShellUi must be used within ShellUiProvider");
  return ctx;
}
