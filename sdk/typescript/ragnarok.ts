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

  login(username: string, password: string): Promise<{ token: string; refresh_token: string }> {
    return this.request("/api/v1/auth/login", {
      method: "POST",
      body: JSON.stringify({ username, password }),
    });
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
}
