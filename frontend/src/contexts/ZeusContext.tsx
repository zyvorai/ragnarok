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
import { approveZeusAction, getZeusActions, rejectZeusAction } from "@/services/api";
import type { ZeusAction, ZeusAgentId, ZeusContext, ZeusMessage } from "@/types";

type ZeusContextValue = {
  context: ZeusContext;
  setContextOverride: (patch: Partial<ZeusContext>) => void;
  selectedAgent: ZeusAgentId;
  setSelectedAgent: (agent: ZeusAgentId) => void;
  sessionId: string | null;
  setSessionId: (id: string | null) => void;
  messages: ZeusMessage[];
  setMessages: React.Dispatch<React.SetStateAction<ZeusMessage[]>>;
  pendingQuestion: string | null;
  setPendingQuestion: (q: string | null) => void;
  /** Shared across ZeusPanel/ZeusActionQueue -- polled once here, not per-consumer. */
  actions: ZeusAction[];
  refreshActions: () => Promise<void>;
  approveAction: (id: string) => Promise<void>;
  rejectAction: (id: string) => Promise<void>;
};

const ZeusCtx = createContext<ZeusContextValue | null>(null);

export function ZeusContextProvider({ children }: { children: ReactNode }) {
  const location = useLocation();
  const selectedClusterId = useClusterStore((s) => s.selectedClusterId);
  const { setPendingActionsCount } = useShellUi();
  const [override, setOverride] = useState<Partial<ZeusContext>>({});
  const [selectedAgent, setSelectedAgent] = useState<ZeusAgentId>("auto");
  const [sessionId, setSessionId] = useState<string | null>(null);
  const [messages, setMessages] = useState<ZeusMessage[]>([]);
  const [pendingQuestion, setPendingQuestion] = useState<string | null>(null);
  const [actions, setActions] = useState<ZeusAction[]>([]);

  const refreshActions = useCallback(async () => {
    try {
      const list = await getZeusActions();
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
      await approveZeusAction(id);
      await refreshActions();
    },
    [refreshActions],
  );

  const rejectAction = useCallback(
    async (id: string) => {
      await rejectZeusAction(id);
      await refreshActions();
    },
    [refreshActions],
  );

  const routeContext = useMemo((): ZeusContext => {
    const path = location.pathname;
    const ctx: ZeusContext = {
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

  const setContextOverride = useCallback((patch: Partial<ZeusContext>) => {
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

  return <ZeusCtx.Provider value={value}>{children}</ZeusCtx.Provider>;
}

// eslint-disable-next-line react-refresh/only-export-components -- hook colocated with its ZeusContextProvider component; standard context+hook pattern.
export function useZeusContext() {
  const ctx = useContext(ZeusCtx);
  if (!ctx) throw new Error("useZeusContext must be used within ZeusContextProvider");
  return ctx;
}
