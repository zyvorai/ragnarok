// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useEffect, useId, useMemo, useRef, useState } from "react";
import { useNavigate, useLocation } from "react-router-dom";
import { useTranslation } from "react-i18next";
import {
  Lock,
  User,
  Loader2,
  ArrowRight,
  Eye,
  EyeOff,
} from "lucide-react";
import { useToastStore } from "@/stores/toast";
import { useLoginReachability } from "@/hooks/useLoginReachability";
import { useAuthMethods } from "@/hooks/useAuthMethods";
import { useCapsLockWarning } from "@/hooks/useCapsLockWarning";
import { useLoginForm } from "@/hooks/useLoginForm";
import { RagnarokAuthShell } from "@/auth/ragnarokLoginBrand";
import { LoginSessionBanner } from "@/components/auth/LoginSessionBanner";
import { LoginAuthMethods } from "@/components/auth/LoginAuthMethods";
import { LoginLdapHint } from "@/components/auth/LoginLdapHint";
import { LoginBackendStatus } from "@/components/auth/LoginBackendStatus";
import { LoginBuildInfo } from "@/components/auth/LoginBuildInfo";
import { LoginRateLimitNotice } from "@/components/auth/LoginRateLimitNotice";
import { SsoSetupPanel } from "@/components/auth/SsoSetupPanel";
import {
  LoginField,
  LoginError,
  LoginSubmit,
  LoginDivider,
  LoginRemember,
} from "@/components/PremiumLoginShell";

export default function Login() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const location = useLocation();
  const addToast = useToastStore((s) => s.addToast);
  const [showSignInChapter, setShowSignInChapter] = useState(false);
  const scrolledToForm = useRef(false);
  const { status: backendStatus, retry: retryBackend } = useLoginReachability();
  const {
    loading: authMethodsLoading,
    error: authConfigError,
    reload: reloadAuthMethods,
    oidcAuthorizeUrl,
    oidcEnabled,
    ldapEnabled,
    localEnabled,
  } = useAuthMethods();
  const formErrorId = useId();
  const capsLockOn = useCapsLockWarning();
  const {
    username,
    password,
    showPassword,
    setShowPassword,
    remember,
    loginError,
    clearError,
    loading,
    formValid,
    passwordRef,
    handleRememberChange,
    handleUsernameChange,
    handleSubmit,
    setPassword,
    mfaCode,
    setMfaCode,
    mfaStep,
  } = useLoginForm(t, navigate, location, addToast);

  const backendOffline = backendStatus === "offline";
  const backendChecking = backendStatus === "checking";
  const backendBlocksSignIn = backendOffline || backendChecking;
  const submitDisabled = !formValid || backendBlocksSignIn;

  useEffect(() => {
    if (!loginError) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") clearError();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [loginError, clearError]);

  useEffect(() => {
    if (!showSignInChapter) {
      scrolledToForm.current = false;
      return;
    }
    if (scrolledToForm.current) return;
    const el = document.getElementById("login-sign-in");
    if (!el) return;
    scrolledToForm.current = true;
    requestAnimationFrame(() => {
      el.scrollIntoView({ behavior: "smooth", block: "start" });
    });
  }, [showSignInChapter]);


  const loginDest = useMemo(() => {
    if (typeof window === "undefined") return { host: "", origin: "", port: "", protocol: "" };
    const { hostname, origin, port, protocol } = window.location;
    return {
      host: hostname || "localhost",
      origin: origin || "",
      port: port || (protocol === "https:" ? "443" : protocol === "http:" ? "80" : ""),
      protocol: protocol.replace(":", "") || "https",
    };
  }, []);

  useEffect(() => {
    document.querySelector<HTMLElement>(".login-store-scroll")?.scrollTo({ top: 0 });
  }, []);

  const scrollToChapter = (id: string) => {
    document.getElementById(id)?.scrollIntoView({ behavior: "smooth", block: "start" });
  };

  const loginMiddleChapters = (
    <>
      <section id="login-product" className="login-chapter login-chapter-product" aria-label="Product">
        <div className="login-chapter-inner">
          <p className="login-chapter-kicker">Product</p>
          <h2 className="login-hero-title">Ragnarok.</h2>
          <p className="login-tagline">
            Confidential computing control plane — attest, operate, and trust this host.
          </p>
          <div className="login-cta">
            <button type="button" className="login-cta-primary" onClick={() => scrollToChapter("login-machine")}>
              See this machine
            </button>
          </div>
        </div>
      </section>
      <section id="login-machine" className="login-chapter login-chapter-destination" aria-label="This machine">
        <div className="login-chapter-inner">
          <p className="login-chapter-kicker">This machine</p>
          <h2 className="login-dest-title">{loginDest.host || "localhost"}.</h2>
          <p className="login-tagline">
            You are signing in to <strong style={{ color: "#fff", fontWeight: 600 }}>Ragnarok</strong> on
            this host — not a public cloud console.
          </p>
          <ul className="login-dest-facts">
            <li className="login-dest-fact">
              <span className="login-dest-fact-label">Product</span>
              <span className="login-dest-fact-value is-display">Ragnarok</span>
            </li>
            <li className="login-dest-fact">
              <span className="login-dest-fact-label">Host</span>
              <span className="login-dest-fact-value">{loginDest.host || "—"}</span>
            </li>
            <li className="login-dest-fact">
              <span className="login-dest-fact-label">Origin</span>
              <span className="login-dest-fact-value">{loginDest.origin || "—"}</span>
            </li>
            <li className="login-dest-fact">
              <span className="login-dest-fact-label">Protocol</span>
              <span className="login-dest-fact-value">
                {loginDest.protocol || "—"}
                {loginDest.port ? ` · ${loginDest.port}` : ""}
              </span>
            </li>
          </ul>
          <div className="login-cta">
            <button type="button" className="login-cta-primary" onClick={() => scrollToChapter("login-sign-in")}>
              Continue to sign in
            </button>
          </div>
        </div>
      </section>
    </>
  );

  return (
    <RagnarokAuthShell
      middleChapters={loginMiddleChapters}
      showSignInChapter={showSignInChapter}
      onOpenSignIn={() => setShowSignInChapter(true)}
      panelHint={oidcAuthorizeUrl ? <>{t("login.panelHintOidc")}</> : undefined}
    >
      <p className="login-sign-in-context">
        Signing in to <strong>Ragnarok</strong>
        {loginDest.host ? (
          <>
            {" "}
            on <span className="login-apple-host">{loginDest.host}</span>
          </>
        ) : null}
      </p>
      <LoginAuthMethods
        loading={authMethodsLoading}
        configError={authConfigError}
        onRetry={reloadAuthMethods}
        localEnabled={localEnabled}
        oidcEnabled={oidcEnabled}
        ldapEnabled={ldapEnabled}
      />

      <LoginLdapHint visible={ldapEnabled && !authMethodsLoading} />

      <form
        onSubmit={handleSubmit}
        autoComplete="on"
        aria-busy={loading || backendChecking || undefined}
        aria-disabled={backendOffline || undefined}
        aria-describedby={loginError ? formErrorId : undefined}
      >
        <LoginSessionBanner />

        {backendStatus === "offline" ? (
          <div className="login-banner login-banner-warning flex items-start gap-2.5 mb-6" role="status">
            <p className="text-xs text-amber-200/90 leading-relaxed">{t("login.backend.offlineHint")}</p>
          </div>
        ) : null}

        {loginError ? (
          <div id={formErrorId}>
            {loginError.retryAfterSeconds ? (
              <LoginRateLimitNotice
                message={loginError.message}
                retryAfterSeconds={loginError.retryAfterSeconds}
              />
            ) : (
              <LoginError message={loginError.message} />
            )}
          </div>
        ) : null}

        <div className="space-y-5">
          <LoginField label={t("auth.username")} id="username">
            <User className="login-field-icon" />
            <input
              id="username"
              type="text"
              value={username}
              onChange={(e) => handleUsernameChange(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  passwordRef.current?.focus();
                }
              }}
              className="login-input"
              placeholder={t("auth.usernamePlaceholder")}
              autoComplete="username"
              autoFocus
              required
              disabled={backendOffline}
              aria-invalid={loginError ? true : undefined}
            />
          </LoginField>

          <LoginField label={t("auth.password")} id="password">
            <Lock className="login-field-icon" />
            <input
              ref={passwordRef}
              id="password"
              type={showPassword ? "text" : "password"}
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              className="login-input !pr-11"
              placeholder={t("auth.passwordPlaceholder")}
              autoComplete="current-password"
              required
              disabled={backendOffline}
              aria-invalid={loginError ? true : undefined}
            />
            <button
              type="button"
              onClick={() => setShowPassword((v) => !v)}
              className="absolute right-3 top-1/2 -translate-y-1/2 text-[hsl(240_3%_46%)] hover:text-[hsl(240_6%_10%)] transition-colors"
              aria-label={showPassword ? t("auth.hidePassword") : t("auth.showPassword")}
              aria-pressed={showPassword}
            >
              {showPassword ? (
                <EyeOff className="h-4 w-4" aria-hidden />
              ) : (
                <Eye className="h-4 w-4" aria-hidden />
              )}
            </button>
          </LoginField>
          {capsLockOn ? (
            <p className="text-xs text-amber-400/90 -mt-2" role="status">
              {t("login.capsLockOn")}
            </p>
          ) : null}
        </div>

        {mfaStep ? (
          <LoginField label={t("auth.mfaCode", { defaultValue: "Authenticator code" })} id="mfa-code">
            <Lock className="login-field-icon" />
            <input
              id="mfa-code"
              type="text"
              inputMode="numeric"
              autoComplete="one-time-code"
              value={mfaCode}
              onChange={(e) => setMfaCode(e.target.value)}
              className="login-input"
              placeholder="000000"
              required
            />
          </LoginField>
        ) : null}

        <LoginRemember
          checked={remember}
          onChange={handleRememberChange}
          label={t("auth.rememberUsername")}
        />
        <p className="text-[10px] text-[hsl(240_4%_62%)] -mt-2 leading-relaxed">{t("auth.rememberHint")}</p>

        {oidcAuthorizeUrl ? (
          <>
            <a
              href={oidcAuthorizeUrl}
              aria-disabled={backendBlocksSignIn || undefined}
              tabIndex={backendBlocksSignIn ? -1 : undefined}
              className={`login-cta-primary w-full mt-2${
                backendBlocksSignIn ? " opacity-50 pointer-events-none cursor-not-allowed" : ""
              }`}
              onClick={(e) => {
                if (backendBlocksSignIn) e.preventDefault();
              }}
            >
              {t("auth.loginWithSSO")}
            </a>
            <LoginDivider label={t("common.or")} />
            <p className="text-[10px] text-[hsl(240_4%_62%)] text-center -mb-1">{t("auth.localAdminBreakGlass")}</p>
          </>
        ) : null}

        <LoginSubmit loading={loading} disabled={submitDisabled}>
          {loading ? (
            <>
              <Loader2 className="h-4 w-4 animate-spin relative z-10" />
              <span className="relative z-10">{t("auth.signingIn")}</span>
            </>
          ) : (
            <>
              <span className="relative z-10">
                {oidcAuthorizeUrl ? t("auth.loginLocalAdmin") : t("auth.loginButton")}
              </span>
              <ArrowRight className="h-4 w-4 relative z-10 group-hover:translate-x-0.5 transition-transform" />
            </>
          )}
        </LoginSubmit>

        {oidcAuthorizeUrl ? <SsoSetupPanel /> : null}

        <LoginBackendStatus status={backendStatus} onRetry={retryBackend} />
        <LoginBuildInfo />
      </form>
    </RagnarokAuthShell>
  );
}
