// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

export type AuthSessionPayload = {
  token: string;
  refreshToken: string;
  user: {
    id: string;
    username: string;
    email: string;
    role: string;
  };
};

export type AuthBroadcastMessage =
  | { type: "logout" }
  | ({ type: "login" } & AuthSessionPayload);

const CHANNEL_NAME = "ragnarok-auth";
const STORAGE_KEY = "ragnarok-auth-bc";

let sharedChannel: BroadcastChannel | null = null;

function getChannel(): BroadcastChannel | null {
  if (typeof BroadcastChannel === "undefined") return null;
  if (!sharedChannel) {
    sharedChannel = new BroadcastChannel(CHANNEL_NAME);
  }
  return sharedChannel;
}

function publish(msg: AuthBroadcastMessage): void {
  getChannel()?.postMessage(msg);
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify({ msg, t: Date.now() }));
    localStorage.removeItem(STORAGE_KEY);
  } catch {
    /* ignore quota / private mode */
  }
}

export function broadcastAuthLogout(): void {
  publish({ type: "logout" });
}

export function broadcastAuthLogin(payload: AuthSessionPayload): void {
  publish({ type: "login", ...payload });
}

export function subscribeAuthBroadcast(handler: (msg: AuthBroadcastMessage) => void): () => void {
  const onMessage = (msg: AuthBroadcastMessage) => {
    if (msg.type === "logout" || msg.type === "login") {
      handler(msg);
    }
  };

  const ch = getChannel();
  const channelListener = (event: MessageEvent<AuthBroadcastMessage>) => {
    if (event.data) onMessage(event.data);
  };

  if (ch) {
    ch.addEventListener("message", channelListener);
  }

  const storageListener = (event: StorageEvent) => {
    if (event.key !== STORAGE_KEY || !event.newValue) return;
    try {
      const parsed = JSON.parse(event.newValue) as { msg?: AuthBroadcastMessage };
      if (parsed.msg) onMessage(parsed.msg);
    } catch {
      /* ignore */
    }
  };

  window.addEventListener("storage", storageListener);

  return () => {
    ch?.removeEventListener("message", channelListener);
    window.removeEventListener("storage", storageListener);
  };
}
