// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useAuthStore } from "@/stores/auth";
import { broadcastAuthLogin, broadcastAuthLogout, type AuthSessionPayload } from "@/auth/authBroadcast";

type AuthUser = AuthSessionPayload["user"];

export function performLogout(): void {
  useAuthStore.getState().logout();
  broadcastAuthLogout();
}

export function performLogin(
  token: string,
  refreshToken: string,
  user: AuthUser,
  options?: { broadcast?: boolean },
): void {
  useAuthStore.getState().login(token, refreshToken, user);
  if (options?.broadcast !== false) {
    broadcastAuthLogin({ token, refreshToken, user });
  }
}
