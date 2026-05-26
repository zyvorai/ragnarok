// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import axios from "axios";

type ApiErrorBody = {
  error?: string;
  code?: string;
};

export type LoginErrorDetails = {
  message: string;
  retryAfterSeconds?: number;
  mfaRequired?: boolean;
};

function readApiErrorMessage(data: unknown): string | null {
  if (!data || typeof data !== "object") return null;
  const msg = (data as ApiErrorBody).error;
  if (typeof msg !== "string") return null;
  const trimmed = msg.trim();
  if (trimmed.length === 0 || trimmed.length > 500) return null;
  return trimmed;
}

export function parseLoginErrorDetails(
  error: unknown,
  t: (key: string, options?: Record<string, unknown>) => string,
): LoginErrorDetails {
  if (axios.isAxiosError(error)) {
    if (!error.response) {
      return { message: t("auth.errorNetwork") };
    }
    const status = error.response.status;
    const apiMessage = readApiErrorMessage(error.response.data);

    if (status === 429) {
      const retryAfter = error.response.headers["retry-after"];
      const seconds = typeof retryAfter === "string" ? parseInt(retryAfter, 10) : NaN;
      if (!Number.isNaN(seconds) && seconds > 0) {
        return {
          message: t("auth.errorRateLimitSeconds", { seconds }),
          retryAfterSeconds: seconds,
        };
      }
      return { message: apiMessage ?? t("auth.errorRateLimit") };
    }
    if (status >= 500) {
      return { message: t("auth.errorServer") };
    }
    if (status === 400 || status === 422) {
      return { message: apiMessage ?? t("auth.errorValidation") };
    }
    if (status === 401 || status === 403) {
      const code =
        typeof (error.response.data as ApiErrorBody)?.error === "string"
          ? (error.response.data as ApiErrorBody).error
          : apiMessage;
      if (code === "mfa_required") {
        return {
          message: t("auth.mfaRequired", { defaultValue: "Enter your authenticator code" }),
          mfaRequired: true,
        };
      }
      if (code === "mfa_setup_required") {
        return {
          message: t("auth.mfaSetupRequired", {
            defaultValue:
              "Your organization requires MFA. Sign in as an administrator to enable MFA on your account, or contact your admin.",
          }),
        };
      }
      return { message: apiMessage ?? t("auth.invalidCredentials") };
    }
    if (apiMessage) {
      return { message: apiMessage };
    }
  }
  return { message: t("auth.invalidCredentials") };
}

export function parseLoginError(
  error: unknown,
  t: (key: string, options?: Record<string, unknown>) => string,
): string {
  return parseLoginErrorDetails(error, t).message;
}
