// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

export {
  broadcastAuthLogin,
  broadcastAuthLogout,
  subscribeAuthBroadcast,
  type AuthBroadcastMessage,
  type AuthSessionPayload,
} from "./authBroadcast";
export { performLogin, performLogout } from "./session";
export { redirectToLogin, isAuthPath, type LoginRedirectReason } from "./redirectToLogin";
export {
  safeRedirectPath,
  buildLoginRedirectFrom,
  normalizeLoginUsername,
  isLoginFormValid,
} from "./safeRedirectPath";
export { friendlyPathFrom } from "./friendlyPath";
export { parseLoginError, parseLoginErrorDetails, type LoginErrorDetails } from "./parseLoginError";
export { decodeJwtPayload, tokenExpiresAtMs, tokenExpiresWithinMs } from "./jwtExp";
export {
  pingBackend,
  pingBackendReady,
  reachabilityFromPing,
  type BackendPingResult,
  type BackendReachability,
} from "./pingBackend";
export {
  RagnarokAuthShell,
  RagnarokLogo,
  resolveLoginAccent,
  REMEMBER_USERNAME_KEY,
  REMEMBER_FLAG_KEY,
  RAGNAROK_OIDC_REDIRECT_URI,
} from "./ragnarokLoginBrand";
export { useRagnarokLoginContent } from "./useRagnarokLoginContent";
