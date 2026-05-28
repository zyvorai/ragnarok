// Auto-generated — run: node scripts/generate-typescript-sdk.mjs
// 26 paths from docs/openapi.yaml

export type GeneratedClientOptions = { baseUrl: string; token?: string };

export class GeneratedRagnarokClient {
  constructor(private opts: GeneratedClientOptions) {}

  private async call(path: string, init: RequestInit = {}): Promise<unknown> {
    const headers: Record<string, string> = {
      "Content-Type": "application/json",
      ...(init.headers as Record<string, string>),
    };
    if (this.opts.token) headers.Authorization = `Bearer ${this.opts.token}`;
    const res = await fetch(`${this.opts.baseUrl.replace(/\/$/, "")}${path}`, { ...init, headers });
    if (!res.ok) throw new Error(`HTTP ${res.status}: ${await res.text()}`);
    return res.json();
  }

  /** /health */
  async health(init: RequestInit = {}): Promise<unknown> {
    return this.call("/health", init);
  }

  /** /api/v1/auth/login */
  async api_v1_auth_login(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/auth/login", init);
  }

  /** /api/v1/auth/sessions */
  async api_v1_auth_sessions(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/auth/sessions", init);
  }

  /** /api/v1/auth/sessions/revoke */
  async api_v1_auth_sessions_revoke(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/auth/sessions/revoke", init);
  }

  /** /api/v1/auth/sessions/user/{username} */
  async api_v1_auth_sessions_user_Byusername(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/auth/sessions/user/{username}", init);
  }

  /** /api/v1/auth/mfa/status */
  async api_v1_auth_mfa_status(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/auth/mfa/status", init);
  }

  /** /api/v1/auth/mfa/setup */
  async api_v1_auth_mfa_setup(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/auth/mfa/setup", init);
  }

  /** /api/v1/auth/mfa/confirm */
  async api_v1_auth_mfa_confirm(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/auth/mfa/confirm", init);
  }

  /** /api/v1/auth/mfa/disable */
  async api_v1_auth_mfa_disable(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/auth/mfa/disable", init);
  }

  /** /api/v1/auth/mfa/backup-codes */
  async api_v1_auth_mfa_backup_codes(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/auth/mfa/backup-codes", init);
  }

  /** /api/v1/settings/security */
  async api_v1_settings_security(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/settings/security", init);
  }

  /** /api/v1/namespaces */
  async api_v1_namespaces(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/namespaces", init);
  }

  /** /api/v1/rbac/custom-roles */
  async api_v1_rbac_custom_roles(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/rbac/custom-roles", init);
  }

  /** /api/v1/rbac/custom-roles/{id} */
  async api_v1_rbac_custom_roles_Byid(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/rbac/custom-roles/{id}", init);
  }

  /** /api/v1/auth/permissions */
  async api_v1_auth_permissions(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/auth/permissions", init);
  }

  /** /api/v1/rbac/matrix */
  async api_v1_rbac_matrix(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/rbac/matrix", init);
  }

  /** /api/v1/vms */
  async api_v1_vms(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/vms", init);
  }

  /** /api/v1/metrics/cluster */
  async api_v1_metrics_cluster(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/metrics/cluster", init);
  }

  /** /api/v1/vms/{id}/metrics */
  async api_v1_vms_Byid_metrics(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/vms/{id}/metrics", init);
  }

  /** /api/v1/users */
  async api_v1_users(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/users", init);
  }

  /** /api/v1/users/{id} */
  async api_v1_users_Byid(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/users/{id}", init);
  }

  /** /api/v1/vms */
  async api_v1_vms(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/vms", init);
  }

  /** /api/v1/platform/phases */
  async api_v1_platform_phases(init: RequestInit = {}): Promise<unknown> {
    return this.call("/api/v1/platform/phases", init);
  }

  /** /platform/v5/api-unification/graphql */
  async platform_v5_api_unification_graphql(init: RequestInit = {}): Promise<unknown> {
    return this.call("/platform/v5/api-unification/graphql", init);
  }

  /** /platform/v5/autonomous-ops/execute */
  async platform_v5_autonomous_ops_execute(init: RequestInit = {}): Promise<unknown> {
    return this.call("/platform/v5/autonomous-ops/execute", init);
  }

  /** /platform/v6/phases */
  async platform_v6_phases(init: RequestInit = {}): Promise<unknown> {
    return this.call("/platform/v6/phases", init);
  }
}
