// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import type { Page, Route } from "@playwright/test";
import { fulfillConfidentialRoute } from "./confidentialHubMocks";

export const mockUser = {
  id: "e2e-user",
  username: "e2e",
  email: "e2e@ragnarok.local",
  role: "admin",
};

export function fakeJwt(expiresInSec = 3600): string {
  const payload = Buffer.from(
    JSON.stringify({ sub: mockUser.id, exp: Math.floor(Date.now() / 1000) + expiresInSec }),
  ).toString("base64url");
  return `e30.${payload}.e2e`;
}

const mockAuthConfig = {
  oidc_enabled: false,
  oidc_authorize_url: null,
  ldap_enabled: false,
  prometheus_url: "http://localhost:9090",
  grafana_url: null,
};

function json(route: Route, body: unknown, status = 200) {
  return route.fulfill({
    status,
    contentType: "application/json",
    body: JSON.stringify(body),
  });
}

async function handleApiV1(route: Route): Promise<void> {
  const url = route.request().url();
  const method = route.request().method();

  if (await fulfillConfidentialRoute(route)) {
    return;
  }

  if (url.includes("/auth/config")) {
    return json(route, mockAuthConfig);
  }

  if (url.includes("/auth/refresh") && method === "POST") {
    return json(route, {
      token: fakeJwt(),
      refresh_token: "e2e-refresh-token",
    });
  }

  if (url.includes("/auth/login") && method === "POST") {
    return json(route, {
      token: fakeJwt(),
      refresh_token: "e2e-refresh-token",
      user: mockUser,
    });
  }

  if (url.includes("/auth/oidc/token") && method === "POST") {
    return json(route, {
      token: fakeJwt(),
      refresh_token: "e2e-refresh-token",
      user: mockUser,
    });
  }

  if (url.includes("/vms")) {
    return json(route, { items: [], total: 0, page: 1, per_page: 20, total_pages: 0 });
  }

  if (url.includes("/metrics/cluster")) {
    return json(route, {
      total_vms: 0,
      running_vms: 0,
      total_cpu_cores: 0,
      used_cpu_cores: 0,
      total_memory_gb: 0,
      used_memory_gb: 0,
      cpu_usage_percent: 0,
      memory_usage_percent: 0,
      timestamp: new Date().toISOString(),
      is_estimated: false,
    });
  }

  if (url.includes("/metrics/capacity")) {
    return json(route, { forecasts: [], recommendations: [] });
  }

  if (url.includes("/clusters")) {
    return json(route, []);
  }

  if (url.includes("/rbac/matrix")) {
    const perms = [
      "vm_read",
      "vm_write",
      "vm_delete",
      "cluster_manage",
      "user_manage",
    ];
    return json(route, {
      roles: ["admin", "developer", "viewer"],
      valid_extra_permissions: perms,
      matrix: perms.map((permission) => ({
        permission,
        description: `${permission} (mock)`,
        admin: true,
        developer: permission !== "vm_delete" && permission !== "user_manage",
        viewer: permission === "vm_read",
      })),
    });
  }

  if (url.includes("/rbac/custom-roles")) {
    return json(route, []);
  }

  if (url.includes("/namespaces")) {
    return json(route, {
      items: [{ name: "ragnarok-vms", status: "Active" }],
      scoped: false,
      default_namespace: "ragnarok-vms",
    });
  }

  if (url.includes("/auth/sessions")) {
    return json(route, []);
  }

  if (url.includes("/auth/mfa")) {
    return json(route, { mfa_enabled: false });
  }

  if (url.includes("/auth/permissions")) {
    return json(route, {
      role: "admin",
      permissions: [
        "vm_read",
        "vm_write",
        "vm_delete",
        "vm_migrate",
        "cluster_manage",
        "user_manage",
        "settings_admin",
        "quota_manage",
        "ai_run",
        "gitops_read",
        "gitops_write",
        "backup_read",
        "audit_read",
        "plugin_manage",
      ],
      allowed_namespaces: [],
      extra_permissions: [],
    });
  }

  if (url.includes("/incidents")) {
    return json(route, { severity: "normal", active_incidents: [], affected_vm_count: 0 });
  }

  if (url.includes("/audit")) {
    return json(route, { entries: [], total: 0 });
  }

  if (url.includes("/ai/cost/cluster-report")) {
    return json(route, {
      total_monthly_cost: 0,
      total_potential_savings: 0,
      cost_per_vm: [],
      cost_trends: [],
      waste_analysis: {
        idle_vms: [],
        over_provisioned_vms: [],
        unused_resources_cost: 0,
        optimization_opportunities: [],
      },
    });
  }

  if (url.includes("/ai/recommendations/cluster")) {
    return json(route, { recommendations: [] });
  }

  if (url.includes("/ai/anomalies")) {
    return json(route, { anomalies: [] });
  }

  if (url.includes("/network-observability/aggregates")) {
    const emptySeries = { query: "", samples: [] };
    return json(route, {
      namespace_filter: null,
      pod_traffic_receive: emptySeries,
      pod_traffic_transmit: emptySeries,
      cilium_forward: emptySeries,
      hubble_flows: emptySeries,
      notes: "",
    });
  }

  if (url.includes("/templates")) {
    return json(route, []);
  }

  if (url.includes("/observability/overview")) {
    return json(route, {
      service_mesh: {
        istio: [],
        linkerd: [],
        scanned_namespaces: 0,
      },
      network: {
        prometheus_url: "http://localhost:9090",
        suggested_queries: [],
        notes: "",
      },
    });
  }

  if (url.includes("/observability/dashboards")) {
    return json(route, { dashboards: [], grafanaUrl: null });
  }

  if (url.includes("/governance/trust-domains")) {
    return json(route, { data: [] });
  }

  if (url.includes("/governance/confidential-audit")) {
    return json(route, { data: [] });
  }

  if (url.includes("/intelligence/features/")) {
    const feature = url.split("/intelligence/features/")[1]?.split(/[/?#]/)[0] ?? "unknown";
    return json(route, {
      feature,
      status: "preview",
      message: "Mock feature status for e2e",
    });
  }

  if (url.includes("/networks") && !url.includes("network-policies") && !url.includes("network-observability")) {
    return json(route, { items: [], total: 0, page: 1, per_page: 20, total_pages: 0 });
  }

  if (url.includes("/volumes")) {
    return json(route, { items: [], total: 0, page: 1, per_page: 20, total_pages: 0 });
  }

  if (url.includes("/storage/class-recommendations")) {
    return json(route, []);
  }

  if (url.includes("/security/report")) {
    return json(route, {
      total_vms: 0,
      average_score: 100,
      critical_count: 0,
      warning_count: 0,
      vm_reports: [],
    });
  }

  if (url.includes("/plugins")) {
    return json(route, { items: [], total: 0, page: 1, per_page: 20, total_pages: 0 });
  }

  if (url.includes("/ipam/")) {
    return json(route, []);
  }

  if (url.includes("/network-policies")) {
    return json(route, []);
  }

  if (url.includes("/backups/velero")) {
    return json(route, []);
  }

  if (url.includes("/backups/restores")) {
    return json(route, []);
  }

  if (url.includes("/backups/policies")) {
    return json(route, []);
  }

  if (url.match(/\/users(?:\?|$|\/)/) && !url.includes("/users/")) {
    return json(route, []);
  }

  if (url.includes("/gitops")) {
    return json(route, []);
  }

  if (url.includes("/snapshot-schedules")) {
    return json(route, []);
  }

  if (url.includes("/quotas")) {
    return json(route, []);
  }

  if (url.includes("/zeus/providers")) {
    return json(route, []);
  }

  if (url.includes("/zeus/models")) {
    return json(route, []);
  }

  if (url.includes("/zeus/routing")) {
    return json(route, { rules: [] });
  }

  if (url.includes("/zeus/agents")) {
    return json(route, {
      agents: [
        ["auto", "Auto"],
        ["architect", "Architect"],
      ],
    });
  }

  if (url.includes("/zeus/actions")) {
    return json(route, []);
  }

  if (url.includes("/zeus/sessions")) {
    return json(route, []);
  }

  if (url.includes("/zeus/ask")) {
    return json(route, {
      sessionId: "e2e-session",
      agentId: "auto",
      copilot: {
        question: "test",
        scope: { kind: "cluster" },
        hypotheses: [],
        recommendations: [],
        trace: [],
        narrative: "Mock Zeus response for e2e.",
      },
      proposedActions: [],
    });
  }

  if (url.includes("/health")) {
    return json(route, { status: "healthy", components: [] });
  }

  return json(route, {});
}

/** Stub backend endpoints used on login and shell load. */
export async function installAuthApiMocks(page: Page): Promise<void> {
  await page.route("**/api/v1/**", handleApiV1);
  await page.route("**/ready**", (route) => json(route, { status: "ready" }));
}

/** Register after installAuthApiMocks — /ready returns unreachable. */
export async function installReadyOffline(page: Page): Promise<void> {
  await page.route("**/ready**", (route) =>
    route.fulfill({ status: 503, contentType: "application/json", body: "{}" }),
  );
}

/** Register after installReadyOffline — /ready returns ready. */
export async function installReadyOnline(page: Page): Promise<void> {
  await page.route("**/ready**", (route) => json(route, { status: "ready" }));
}

/** Register after installAuthApiMocks — /ready returns degraded. */
export async function installReadyDegraded(page: Page): Promise<void> {
  await page.route("**/ready**", (route) => json(route, { status: "degraded" }));
}

/** Register after installAuthApiMocks — delays /ready (login shows checking state). */
export async function installDelayedReady(page: Page, delayMs = 700): Promise<void> {
  await page.route("**/ready**", async (route) => {
    await new Promise((resolve) => setTimeout(resolve, delayMs));
    return json(route, { status: "ready" });
  });
}

/** Register after installAuthApiMocks — enables SSO button on login. */
export async function installOidcEnabledMocks(page: Page): Promise<void> {
  await page.route("**/api/v1/auth/config**", (route) =>
    json(route, {
      ...mockAuthConfig,
      oidc_enabled: true,
      oidc_authorize_url: "https://idp.example/oauth/authorize",
    }),
  );
}

/** Register after installAuthApiMocks — delays OIDC config (shows loading state). */
export async function installDelayedOidcAuthConfig(
  page: Page,
  delayMs = 700,
): Promise<void> {
  await page.route("**/api/v1/auth/config**", async (route) => {
    await new Promise((resolve) => setTimeout(resolve, delayMs));
    return json(route, {
      ...mockAuthConfig,
      oidc_enabled: true,
      oidc_authorize_url: "https://idp.example/oauth/authorize",
    });
  });
}

/** Register after installAuthApiMocks — auth config request fails. */
export async function installAuthConfigFailure(page: Page): Promise<void> {
  await page.route("**/api/v1/auth/config**", (route) =>
    route.fulfill({
      status: 503,
      contentType: "application/json",
      body: JSON.stringify({ error: "config unavailable" }),
    }),
  );
}

/** Register after installAuthApiMocks — shows LDAP hint on login. */
export async function installLdapEnabledMocks(page: Page): Promise<void> {
  await page.route("**/api/v1/auth/config**", (route) =>
    json(route, {
      ...mockAuthConfig,
      ldap_enabled: true,
    }),
  );
}

/** Register after installAuthApiMocks — LDAP hint and SSO link together. */
export async function installLdapOidcMocks(page: Page): Promise<void> {
  await page.route("**/api/v1/auth/config**", (route) =>
    json(route, {
      ...mockAuthConfig,
      ldap_enabled: true,
      oidc_enabled: true,
      oidc_authorize_url: "https://idp.example/oauth/authorize",
    }),
  );
}

/** Register after installAuthApiMocks — returns 401 for VM API calls. */
export async function installVmsUnauthorized(page: Page): Promise<void> {
  await page.route("**/api/v1/vms**", (route) =>
    route.fulfill({
      status: 401,
      contentType: "application/json",
      body: JSON.stringify({ error: "unauthorized" }),
    }),
  );
}

/**
 * Register after installAuthApiMocks — protected APIs return 401; refresh fails.
 * Use with an expired JWT to exercise session_expired redirect.
 */
export async function installSessionExpiredApi(page: Page): Promise<void> {
  await page.route("**/api/v1/**", async (route) => {
    const url = route.request().url();
    if (url.includes("/auth/config")) {
      return json(route, mockAuthConfig);
    }
    if (url.includes("/auth/refresh")) {
      return route.fulfill({
        status: 401,
        contentType: "application/json",
        body: JSON.stringify({ error: "refresh token expired" }),
      });
    }
    return route.fulfill({
      status: 401,
      contentType: "application/json",
      body: JSON.stringify({ error: "unauthorized" }),
    });
  });
}

/** Register after installAuthApiMocks — forces refresh endpoint to fail. */
export async function installRefreshFailure(page: Page): Promise<void> {
  await page.route("**/api/v1/auth/refresh**", (route) =>
    route.fulfill({
      status: 401,
      contentType: "application/json",
      body: JSON.stringify({ error: "refresh token expired" }),
    }),
  );
}

export const REMEMBER_USERNAME_KEY = "ragnarok.login.username";
export const REMEMBER_FLAG_KEY = "ragnarok.login.remember";

/** Override login to return HTTP 429 with Retry-After (register after installAuthApiMocks). */
export async function installLoginRateLimit(
  page: Page,
  retryAfterSec = 3,
): Promise<void> {
  await page.route("**/api/v1/auth/login**", (route) => {
    if (route.request().method() !== "POST") {
      return route.continue();
    }
    return route.fulfill({
      status: 429,
      contentType: "application/json",
      headers: { "retry-after": String(retryAfterSec) },
      body: JSON.stringify({ error: "Too many sign-in attempts" }),
    });
  });
}

export async function loginViaUi(page: Page): Promise<void> {
  await page.goto("/login");
  await page.getByRole("textbox", { name: "Username" }).fill(mockUser.username);
  await page.getByRole("textbox", { name: "Password" }).fill("secret");
  await page.getByRole("button", { name: "Sign in", exact: true }).click();
  await page.waitForURL("/", { timeout: 15_000 });
}

export async function seedAuthenticatedSession(
  page: Page,
  expiresInSec = 3600,
): Promise<void> {
  const token = fakeJwt(expiresInSec);
  await page.addInitScript(
    ({ key, state }) => {
      sessionStorage.setItem(key, JSON.stringify({ state, version: 0 }));
    },
    {
      key: "ragnarok-auth",
      state: {
        token,
        refreshToken: "e2e-refresh-token",
        user: mockUser,
        permissions: [],
        isAuthenticated: true,
      },
    },
  );
}
