// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

export type BackendReachability = "checking" | "online" | "offline" | "degraded";

export type BackendPingResult = {
  reachable: boolean;
  status?: string;
};

function readyUrl(): string {
  const base = (import.meta.env.VITE_API_URL || "").replace(/\/$/, "");
  return `${base}/ready`;
}

export async function pingBackend(signal?: AbortSignal): Promise<BackendPingResult> {
  try {
    const res = await fetch(readyUrl(), { signal, cache: "no-store" });
    if (!res.ok) return { reachable: false };
    const data = (await res.json()) as { status?: string };
    const status = data.status ?? "unknown";
    const reachable = status === "ready" || status === "degraded";
    return { reachable, status };
  } catch {
    return { reachable: false };
  }
}

/** @deprecated Use pingBackend — returns true only when status is `ready`. */
export async function pingBackendReady(signal?: AbortSignal): Promise<boolean> {
  const result = await pingBackend(signal);
  return result.status === "ready";
}

export function reachabilityFromPing(result: BackendPingResult): BackendReachability {
  if (!result.reachable) return "offline";
  if (result.status === "degraded") return "degraded";
  return "online";
}
