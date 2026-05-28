// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { create } from "zustand";

export type SseConnection = "connecting" | "live" | "offline";

interface SseConnectionState {
  connection: SseConnection;
  setConnection: (connection: SseConnection) => void;
}

export const useSseConnectionStore = create<SseConnectionState>((set) => ({
  connection: "connecting",
  setConnection: (connection) => set({ connection }),
}));
