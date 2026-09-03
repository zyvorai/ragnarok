// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { createContext, useCallback, useContext, useMemo, useState, type Dispatch, type ReactNode, type SetStateAction } from "react";

type ShellUiContextValue = {
  browseOpen: boolean;
  setBrowseOpen: Dispatch<SetStateAction<boolean>>;
  spotlightOpen: boolean;
  setSpotlightOpen: Dispatch<SetStateAction<boolean>>;
  openBrowse: () => void;
  openSpotlight: () => void;
};

const ShellUiContext = createContext<ShellUiContextValue | null>(null);

export function ShellUiProvider({ children }: { children: ReactNode }) {
  const [browseOpen, setBrowseOpen] = useState(false);
  const [spotlightOpen, setSpotlightOpen] = useState(false);

  const openBrowse = useCallback(() => {
    setBrowseOpen(true);
  }, []);

  const openSpotlight = useCallback(() => {
    setSpotlightOpen(true);
    setBrowseOpen(false);
  }, []);

  const value = useMemo(
    () => ({
      browseOpen,
      setBrowseOpen,
      spotlightOpen,
      setSpotlightOpen,
      openBrowse,
      openSpotlight,
    }),
    [browseOpen, spotlightOpen, openBrowse, openSpotlight],
  );

  return <ShellUiContext.Provider value={value}>{children}</ShellUiContext.Provider>;
}

// eslint-disable-next-line react-refresh/only-export-components -- hook colocated with its ShellUiProvider component; standard context+hook pattern.
export function useShellUi() {
  const ctx = useContext(ShellUiContext);
  if (!ctx) throw new Error("useShellUi must be used within ShellUiProvider");
  return ctx;
}
