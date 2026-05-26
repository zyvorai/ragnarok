// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useCallback, useEffect, useState } from "react";
import { getAuthConfig } from "@/services/api";
import type { AuthConfig } from "@/types";

export function useAuthMethods() {
  const [config, setConfig] = useState<AuthConfig | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(false);
  const [reloadToken, setReloadToken] = useState(0);

  const reload = useCallback(() => setReloadToken((n) => n + 1), []);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(false);
    getAuthConfig()
      .then((c) => {
        if (!cancelled) setConfig(c);
      })
      .catch(() => {
        if (!cancelled) setError(true);
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [reloadToken]);

  useEffect(() => {
    const onVisible = () => {
      if (document.visibilityState === "visible" && error) {
        reload();
      }
    };
    document.addEventListener("visibilitychange", onVisible);
    return () => document.removeEventListener("visibilitychange", onVisible);
  }, [error, reload]);

  const oidcAuthorizeUrl =
    config?.oidc_enabled && config.oidc_authorize_url ? config.oidc_authorize_url : null;

  return {
    loading,
    error,
    config,
    reload,
    oidcAuthorizeUrl,
    oidcEnabled: Boolean(oidcAuthorizeUrl),
    ldapEnabled: Boolean(config?.ldap_enabled),
    localEnabled: true,
  };
}
