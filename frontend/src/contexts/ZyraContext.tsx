// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from "react";
import { useLocation } from "react-router-dom";
import { useClusterStore } from "@/stores/cluster";
import { useShellUi } from "@/contexts/ShellUiContext";
import { approveZyraAction, getZyraActions, rejectZyraAction } from "@/services/api";
import type { ZyraAction, ZyraAgentId, ZyraContext, ZyraMessage } from "@/types";

type ZyraContextValue = {
  context: ZyraContext;
  setContextOverride: (patch: Partial<ZyraContext>) => void;
  selectedAgent: ZyraAgentId;
  setSelectedAgent: (agent: ZyraAgentId) => void;
  sessionId: string | null;
  setSessionId: (id: string | null) => void;
  messages: ZyraMessage[];
  setMessages: React.Dispatch<React.SetStateAction<ZyraMessage[]>>;
  pendingQuestion: string | null;
  setPendingQuestion: (q: string | null) => void;
  /** Shared across ZyraPanel/ZyraActionQueue -- polled once here, not per-consumer. */
  actions: ZyraAction[];
  refreshActions: () => Promise<void>;
  approveAction: (id: string) => Promise<void>;
  rejectAction: (id: string) => Promise<void>;
};

const ZyraCtx = createContext<ZyraContextValue | null>(null);

export function ZyraContextProvider({ children }: { children: ReactNode }) {
  const location = useLocation();
  const selectedClusterId = useClusterStore((s) => s.selectedClusterId);
  const { setPendingActionsCount } = useShellUi();
  const [override, setOverride] = useState<Partial<ZyraContext>>({});
  const [selectedAgent, setSelectedAgent] = useState<ZyraAgentId>("auto");
  const [sessionId, setSessionId] = useState<string | null>(null);
  const [messages, setMessages] = useState<ZyraMessage[]>([]);
  const [pendingQuestion, setPendingQuestion] = useState<string | null>(null);
  const [actions, setActions] = useState<ZyraAction[]>([]);

  const refreshActions = useCallback(async () => {
    try {
      const list = await getZyraActions();
      setActions(list);
      setPendingActionsCount(list.filter((a) => a.status === "pending").length);
    } catch {
      /* ignore */
    }
  }, [setPendingActionsCount]);

  useEffect(() => {
    void refreshActions();
    const t = setInterval(() => void refreshActions(), 30000);
    return () => clearInterval(t);
  }, [refreshActions]);

  const approveAction = useCallback(
    async (id: string) => {
      await approveZyraAction(id);
      await refreshActions();
    },
    [refreshActions],
  );

  const rejectAction = useCallback(
    async (id: string) => {
      await rejectZyraAction(id);
      await refreshActions();
    },
    [refreshActions],
  );

  const routeContext = useMemo((): ZyraContext => {
    const path = location.pathname;
    const ctx: ZyraContext = {
      pagePath: path,
      clusterId: selectedClusterId ?? undefined,
    };
    const vmMatch = path.match(/^\/vms\/([^/]+)/);
    if (vmMatch) {
      const vmId = decodeURIComponent(vmMatch[1]);
      ctx.vmId = vmId;
      if (vmId.includes("/")) {
        const [ns, name] = vmId.split("/");
        ctx.namespace = ns;
        ctx.vmName = name;
      } else {
        ctx.vmName = vmId;
      }
    }
    const incidentMatch = path.match(/^\/incidents/);
    if (incidentMatch) {
      const params = new URLSearchParams(location.search);
      const inc = params.get("id");
      if (inc) ctx.incidentId = inc;
    }
    return ctx;
  }, [location.pathname, location.search, selectedClusterId]);

  const context = useMemo(
    () => ({ ...routeContext, ...override }),
    [routeContext, override],
  );

  useEffect(() => {
    setOverride({});
  }, [location.pathname]);

  const setContextOverride = useCallback((patch: Partial<ZyraContext>) => {
    setOverride((prev) => ({ ...prev, ...patch }));
  }, []);

  const value = useMemo(
    () => ({
      context,
      setContextOverride,
      selectedAgent,
      setSelectedAgent,
      sessionId,
      setSessionId,
      messages,
      setMessages,
      pendingQuestion,
      setPendingQuestion,
      actions,
      refreshActions,
      approveAction,
      rejectAction,
    }),
    [
      context,
      setContextOverride,
      selectedAgent,
      sessionId,
      messages,
      pendingQuestion,
      actions,
      refreshActions,
      approveAction,
      rejectAction,
    ],
  );

  return <ZyraCtx.Provider value={value}>{children}</ZyraCtx.Provider>;
}

// eslint-disable-next-line react-refresh/only-export-components -- hook colocated with its ZyraContextProvider component; standard context+hook pattern.
export function useZyraContext() {
  const ctx = useContext(ZyraCtx);
  if (!ctx) throw new Error("useZyraContext must be used within ZyraContextProvider");
  return ctx;
}
