// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useRef, useState } from "react";
import { Link, useNavigate, useSearchParams } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { Loader2, ArrowLeft } from "lucide-react";
import { exchangeOidcCode } from "@/services/api";
import { useToastStore } from "@/stores/toast";
import { useAuthHydrated } from "@/hooks/useAuthHydrated";
import { parseLoginErrorDetails, performLogin } from "@/auth";
import { useAuthStore } from "@/stores/auth";
import { RagnarokAuthShell } from "@/auth/ragnarokLoginBrand";
import { LoginError } from "@/components/PremiumLoginShell";

type CallbackStatus = "loading" | "error";

const OIDC_QUERY_KEYS = ["code", "error", "error_description", "state"] as const;

export default function OidcCallback() {
  const { t } = useTranslation();
  const [params] = useSearchParams();
  const navigate = useNavigate();
  const hydrated = useAuthHydrated();
  const isAuthenticated = useAuthStore((s) => s.isAuthenticated);
  const addToast = useToastStore((s) => s.addToast);
  const [status, setStatus] = useState<CallbackStatus>("loading");
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const handledRef = useRef(false);

  useEffect(() => {
    if (!hydrated || handledRef.current) return;

    const oidcError = params.get("error");
    const oidcErrorDescription = params.get("error_description");
    const code = params.get("code");

    const stripOidcQuery = () => {
      const next = new URLSearchParams(params);
      OIDC_QUERY_KEYS.forEach((k) => next.delete(k));
      const search = next.toString();
      navigate({ pathname: "/auth/callback", search: search ? `?${search}` : "" }, { replace: true });
    };

    if (!oidcError && !code && isAuthenticated) {
      handledRef.current = true;
      navigate("/", { replace: true });
      return;
    }

    if (oidcError) {
      handledRef.current = true;
      const msg =
        oidcErrorDescription?.replace(/\+/g, " ") ??
        (oidcError === "access_denied"
          ? t("login.oidc.accessDenied")
          : t("login.oidc.errorGeneric", { code: oidcError }));
      setErrorMessage(msg);
      setStatus("error");
      addToast(msg, "error");
      stripOidcQuery();
      return;
    }

    if (!code) {
      handledRef.current = true;
      const msg = t("login.oidc.missingCode");
      setErrorMessage(msg);
      setStatus("error");
      addToast(msg, "error");
      return;
    }

    handledRef.current = true;

    void (async () => {
      try {
        const res = await exchangeOidcCode(code);
        performLogin(
          res.token,
          res.refresh_token,
          res.user as { id: string; username: string; email: string; role: string },
        );
        addToast(t("login.oidc.signedInToast"), "success");
        navigate("/", { replace: true });
      } catch (err) {
        const msg = parseLoginErrorDetails(err, t).message;
        setErrorMessage(msg);
        setStatus("error");
        addToast(msg, "error");
        stripOidcQuery();
      }
    })();
  }, [params, navigate, addToast, t, hydrated, isAuthenticated]);

  return (
    <RagnarokAuthShell
      showFeatures={false}
      showSkipToContent={false}
      showSignInChapter
      panelTitle={status === "error" ? t("login.oidc.errorTitle") : t("login.oidc.signingInTitle")}
      panelSubtitle={
        status === "error" ? t("login.oidc.errorSubtitle") : t("login.oidc.signingInSubtitle")
      }
    >
      <div className="flex flex-col items-center gap-5 py-4">
        {!hydrated || status === "loading" ? (
          <>
            <Loader2 className="h-10 w-10 animate-spin text-violet-400" aria-hidden />
            <p className="text-sm text-slate-400 text-center leading-relaxed">
              {t("login.oidc.loadingBody")}
            </p>
            <p className="text-xs text-slate-600" aria-live="polite">
              {t("login.oidc.pleaseWait")}
            </p>
          </>
        ) : (
          <>
            {errorMessage ? <LoginError message={errorMessage} /> : null}
            <Link
              to="/login"
              className="login-btn-secondary w-full flex items-center justify-center gap-2"
            >
              <ArrowLeft className="h-4 w-4" aria-hidden />
              {t("login.oidc.backToSignIn")}
            </Link>
          </>
        )}
      </div>
    </RagnarokAuthShell>
  );
}
