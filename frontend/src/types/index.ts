// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

export interface AuthConfig {
  oidc_enabled: boolean;
  oidc_authorize_url: string | null;
  ldap_enabled?: boolean;
  local_enabled?: boolean;
  local_fallback?: boolean;
}

export interface OidcDiscoveryResult {
  configured: boolean;
  ok?: boolean;
  message?: string;
  source?: string;
  issuer?: string;
  authorization_endpoint?: string | null;
  token_endpoint?: string | null;
  userinfo_endpoint?: string | null;
  client_id?: string | null;
  redirect_uri?: string | null;
  client_secret_set?: boolean;
  admin_groups?: string[];
  developer_groups?: string[];
}
