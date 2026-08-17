// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import {
  approveZeusAction,
  askZeus,
  getZeusActions,
  getZeusMessages,
  rejectZeusAction,
} from "@/services/api";
import { useZeusContext } from "@/contexts/ZeusContext";
import { useShellUi } from "@/contexts/ShellUiContext";
import type { ZeusAction, ZeusAskResponse } from "@/types";

import { useAuthStore } from "@/stores/auth";
import { useClusterStore } from "@/stores/cluster";

const API_URL = import.meta.env.VITE_API_URL || "";

export function useZeus() {
  const authToken = useAuthStore((s) => s.token);
  const selectedClusterId = useClusterStore((s) => s.selectedClusterId);
  const {
    context,
    selectedAgent,
    sessionId,
    setSessionId,
    messages,
    setMessages,
    pendingQuestion,
    setPendingQuestion,
  } = useZeusContext();
  const { setPendingActionsCount } = useShellUi();
  const [loading, setLoading] = useState(false);
  const [streamingText, setStreamingText] = useState("");
  const [actions, setActions] = useState<ZeusAction[]>([]);
  const [error, setError] = useState<string | null>(null);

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

  const loadSession = useCallback(
    async (sid: string) => {
      try {
        const msgs = await getZeusMessages(sid);
        setMessages(msgs);
        setSessionId(sid);
      } catch {
        setError("Failed to load conversation");
      }
    },
    [setMessages, setSessionId],
  );

  const ask = useCallback(
    async (question: string, useStream = true): Promise<ZeusAskResponse | null> => {
      if (!question.trim()) return null;
      setLoading(true);
      setError(null);
      setStreamingText("");

      if (useStream && authToken) {
        try {
          const params = new URLSearchParams({
            question: question.trim(),
            ...(sessionId ? { session_id: sessionId } : {}),
            ...(selectedAgent !== "auto" ? { agent_id: selectedAgent } : {}),
            ...(context.vmId ? { vm_id: context.vmId } : {}),
            ...(context.incidentId ? { incident_id: context.incidentId } : {}),
          });
          const headers: Record<string, string> = {
            Authorization: `Bearer ${authToken}`,
          };
          if (selectedClusterId) headers["X-Cluster-Id"] = selectedClusterId;

          const resp = await fetch(`${API_URL}/api/v1/zeus/ask/stream?${params}`, { headers });
          if (!resp.ok || !resp.body) throw new Error("Stream failed");

          const reader = resp.body.getReader();
          const decoder = new TextDecoder();
          let buffer = "";
          let finalData: ZeusAskResponse | null = null;

          // eslint-disable-next-line no-constant-condition -- SSE reader loop; terminates via the `break` below on `done`.
          while (true) {
            const { done, value } = await reader.read();
            if (done) break;
            buffer += decoder.decode(value, { stream: true });
            const parts = buffer.split("\n\n");
            buffer = parts.pop() ?? "";
            for (const part of parts) {
              const lines = part.split("\n");
              let event = "message";
              let data = "";
              for (const line of lines) {
                if (line.startsWith("event:")) event = line.slice(6).trim();
                if (line.startsWith("data:")) data += line.slice(5).trim();
              }
              if (event === "token") {
                setStreamingText((prev) => prev + data);
              } else if (event === "done") {
                const parsed = JSON.parse(data) as {
                  sessionId: string;
                  copilot: ZeusAskResponse["copilot"];
                  proposedActions: ZeusAction[];
                };
                finalData = {
                  sessionId: parsed.sessionId,
                  agentId: selectedAgent,
                  copilot: parsed.copilot,
                  proposedActions: parsed.proposedActions,
                };
              }
            }
          }

          if (finalData) {
            setSessionId(finalData.sessionId);
            setMessages((prev) => [
              ...prev,
              {
                id: `u-${Date.now()}`,
                sessionId: finalData!.sessionId,
                role: "user",
                content: question.trim(),
                createdAt: new Date().toISOString(),
              },
              {
                id: `a-${Date.now()}`,
                sessionId: finalData!.sessionId,
                role: "assistant",
                content: finalData!.copilot.narrative ?? "Analysis complete.",
                response: finalData!.copilot,
                agentId: finalData!.agentId,
                createdAt: new Date().toISOString(),
              },
            ]);
            void refreshActions();
            setLoading(false);
            setStreamingText("");
            return finalData;
          }
        } catch {
          /* fall through to non-streaming */
        }
      }

      try {
        const res = await askZeus({
          question: question.trim(),
          sessionId: sessionId ?? undefined,
          agentId: selectedAgent !== "auto" ? selectedAgent : undefined,
          vmId: context.vmId,
          incidentId: context.incidentId,
          context,
        });
        setSessionId(res.sessionId);
        setMessages((prev) => [
          ...prev,
          {
            id: `u-${Date.now()}`,
            sessionId: res.sessionId,
            role: "user",
            content: question.trim(),
            createdAt: new Date().toISOString(),
          },
          {
            id: `a-${Date.now()}`,
            sessionId: res.sessionId,
            role: "assistant",
            content: res.copilot.narrative ?? "Analysis complete.",
            response: res.copilot,
            agentId: res.agentId,
            createdAt: new Date().toISOString(),
          },
        ]);
        void refreshActions();
        return res;
      } catch {
        setError("Zeus request failed");
        return null;
      } finally {
        setLoading(false);
        setStreamingText("");
      }
    },
    [
      authToken,
      selectedClusterId,
      sessionId,
      selectedAgent,
      context,
      setSessionId,
      setMessages,
      refreshActions,
    ],
  );

  useEffect(() => {
    if (pendingQuestion) {
      const q = pendingQuestion;
      setPendingQuestion(null);
      void ask(q);
    }
  }, [pendingQuestion, ask, setPendingQuestion]);

  const approveAction = async (id: string) => {
    await approveZeusAction(id);
    await refreshActions();
  };

  const rejectAction = async (id: string) => {
    await rejectZeusAction(id);
    await refreshActions();
  };

  return {
    ask,
    loadSession,
    loading,
    streamingText,
    messages,
    actions,
    error,
    approveAction,
    rejectAction,
    refreshActions,
  };
}
