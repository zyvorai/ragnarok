// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { createContext, useCallback, useContext, useMemo, useState, type Dispatch, type ReactNode, type SetStateAction } from "react";

type ShellUiContextValue = {
  browseOpen: boolean;
  setBrowseOpen: Dispatch<SetStateAction<boolean>>;
  /** @deprecated use zeusRailOpen */
  copilotOpen: boolean;
  /** @deprecated use setZeusRailOpen */
  setCopilotOpen: Dispatch<SetStateAction<boolean>>;
  zeusRailOpen: boolean;
  setZeusRailOpen: Dispatch<SetStateAction<boolean>>;
  pendingActionsCount: number;
  setPendingActionsCount: Dispatch<SetStateAction<number>>;
  spotlightOpen: boolean;
  setSpotlightOpen: Dispatch<SetStateAction<boolean>>;
  openBrowse: () => void;
  /** @deprecated use openZeus */
  openCopilot: () => void;
  openZeus: () => void;
  openSpotlight: () => void;
};

const ShellUiContext = createContext<ShellUiContextValue | null>(null);

export function ShellUiProvider({ children }: { children: ReactNode }) {
  const [browseOpen, setBrowseOpen] = useState(false);
  const [zeusRailOpen, setZeusRailOpen] = useState(true);
  const [pendingActionsCount, setPendingActionsCount] = useState(0);
  const [spotlightOpen, setSpotlightOpen] = useState(false);

  const openBrowse = useCallback(() => {
    setBrowseOpen(true);
    setZeusRailOpen(false);
  }, []);

  const openZeus = useCallback(() => {
    setZeusRailOpen(true);
    setBrowseOpen(false);
  }, []);

  const openCopilot = openZeus;

  const openSpotlight = useCallback(() => {
    setSpotlightOpen(true);
    setBrowseOpen(false);
  }, []);

  const value = useMemo(
    () => ({
      browseOpen,
      setBrowseOpen,
      copilotOpen: zeusRailOpen,
      setCopilotOpen: setZeusRailOpen,
      zeusRailOpen,
      setZeusRailOpen,
      pendingActionsCount,
      setPendingActionsCount,
      spotlightOpen,
      setSpotlightOpen,
      openBrowse,
      openCopilot,
      openZeus,
      openSpotlight,
    }),
    [browseOpen, zeusRailOpen, pendingActionsCount, spotlightOpen, openBrowse, openCopilot, openZeus, openSpotlight],
  );

  return <ShellUiContext.Provider value={value}>{children}</ShellUiContext.Provider>;
}

// eslint-disable-next-line react-refresh/only-export-components -- hook colocated with its ShellUiProvider component; standard context+hook pattern.
export function useShellUi() {
  const ctx = useContext(ShellUiContext);
  if (!ctx) throw new Error("useShellUi must be used within ShellUiProvider");
  return ctx;
}
