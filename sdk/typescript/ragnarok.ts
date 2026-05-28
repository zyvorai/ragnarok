// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

export type RagnarokClientOptions = {
  baseUrl: string;
  token?: string;
};

export class RagnarokClient {
  private baseUrl: string;
  private token?: string;

  constructor(opts: RagnarokClientOptions) {
    this.baseUrl = opts.baseUrl.replace(/\/$/, "");
    this.token = opts.token;
  }

  private async request<T>(path: string, init: RequestInit = {}): Promise<T> {
    const headers: Record<string, string> = {
      "Content-Type": "application/json",
      ...(init.headers as Record<string, string>),
    };
    if (this.token) headers.Authorization = `Bearer ${this.token}`;
    const res = await fetch(`${this.baseUrl}${path}`, { ...init, headers });
    if (!res.ok) {
      const body = await res.text();
      throw new Error(`Ragnarok API ${res.status}: ${body}`);
    }
    return res.json() as Promise<T>;
  }

  health(): Promise<{ status: string; version?: string }> {
    return this.request("/health");
  }

  login(
    username: string,
    password: string,
    mfaCode?: string,
  ): Promise<{ token: string; refresh_token: string }> {
    return this.request("/api/v1/auth/login", {
      method: "POST",
      body: JSON.stringify({ username, password, mfa_code: mfaCode }),
    });
  }

  listSessions(username?: string): Promise<unknown[]> {
    const q = username ? `?username=${encodeURIComponent(username)}` : "";
    return this.request(`/api/v1/auth/sessions${q}`);
  }

  revokeSessions(body: {
    session_id?: string;
    username?: string;
    revoke_all?: boolean;
  }): Promise<unknown> {
    return this.request("/api/v1/auth/sessions/revoke", {
      method: "POST",
      body: JSON.stringify(body),
    });
  }

  mfaStatus(): Promise<{ mfa_enabled: boolean; backup_codes_remaining?: number }> {
    return this.request("/api/v1/auth/mfa/status");
  }

  listNamespaces(): Promise<{ namespaces: string[] }> {
    return this.request("/api/v1/namespaces");
  }

  listCustomRoles(): Promise<unknown[]> {
    return this.request("/api/v1/rbac/custom-roles");
  }

  securitySettings(): Promise<{ require_mfa: boolean }> {
    return this.request("/api/v1/settings/security");
  }

  listVms(params?: { limit?: number }): Promise<unknown> {
    const q = params?.limit ? `?limit=${params.limit}` : "";
    return this.request(`/api/v1/vms${q}`);
  }

  permissionMatrix(): Promise<{ roles: string[]; matrix: unknown[] }> {
    return this.request("/api/v1/rbac/matrix");
  }

  myPermissions(): Promise<{ role: string; permissions: string[] }> {
    return this.request("/api/v1/auth/permissions");
  }

  observabilityOverview(): Promise<unknown> {
    return this.request("/api/v1/observability/overview");
  }

  /** Platform phase catalog (16–790) */
  getPhaseCatalog(): Promise<{ fromPhase: number; toPhase: number; phases: unknown[] }> {
    return this.request("/api/v1/platform/phases");
  }

  /** GraphQL gateway (phases 701–710) */
  graphqlQuery(query: string, variables?: Record<string, unknown>): Promise<unknown> {
    return this.request("/platform/v5/api-unification/graphql", {
      method: "POST",
      body: JSON.stringify({ query, variables: variables ?? {} }),
    });
  }

  /** Autonomous remediation execute (phases 721–730) */
  executeAutonomousRemediation(body: {
    vmId: string;
    action: string;
    namespace?: string;
  }): Promise<unknown> {
    return this.request("/platform/v5/autonomous-ops/execute", {
      method: "POST",
      body: JSON.stringify(body),
    });
  }

  /** v6 phase batch (741–790) */
  getV6Phases(from = 741, to = 790): Promise<unknown> {
    return this.request(`/platform/v6/phases?from=${from}&to=${to}`);
  }

  /** Transformer NLP intent (ROADMAP v1.1.0) */
  inferTransformerNlp(body: { prompt: string }): Promise<unknown> {
    return this.request("/intelligence/nlp/transformer", {
      method: "POST",
      body: JSON.stringify(body),
    });
  }

  /** v7 phase batch (791–840) */
  getV7Phases(from = 791, to = 840): Promise<unknown> {
    return this.request(`/platform/v7/phases?from=${from}&to=${to}`);
  }

  /** Finance trading desks (571–580) */
  listFinanceDesks(): Promise<unknown> {
    return this.request("/platform/v4/finance-trading/desks");
  }
}
