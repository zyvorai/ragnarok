// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect } from "react";
import { useNavigate } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { subscribeAuthBroadcast } from "@/auth/authBroadcast";
import { isAuthPath } from "@/auth/redirectToLogin";
import { performLogin } from "@/auth/session";
import { safeRedirectPath } from "@/auth/safeRedirectPath";
import { useAuthStore } from "@/stores/auth";
import { useToastStore } from "@/stores/toast";

/** Sync logout and login across browser tabs. */
export function useAuthSessionSync() {
  const navigate = useNavigate();
  const { t } = useTranslation();
  const addToast = useToastStore((s) => s.addToast);

  useEffect(() => {
    return subscribeAuthBroadcast((msg) => {
      if (msg.type === "logout") {
        useAuthStore.getState().logout();
        if (!isAuthPath(window.location.pathname)) {
          navigate("/login", { state: { reason: "signed_out" }, replace: true });
        }
        return;
      }

      if (msg.type === "login") {
        const wasAuthenticated = useAuthStore.getState().isAuthenticated;
        if (!wasAuthenticated) {
          performLogin(msg.token, msg.refreshToken, msg.user, { broadcast: false });
          if (isAuthPath(window.location.pathname)) {
            addToast(t("login.signedInOtherTab"), "success");
            navigate(safeRedirectPath(null, "/"), { replace: true });
          }
        }
      }
    });
  }, [navigate, addToast, t]);
}
