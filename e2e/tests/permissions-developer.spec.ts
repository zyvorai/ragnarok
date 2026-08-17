// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, mockUser, fakeJwt } from "../fixtures/mockApi";

const developerPermissions = {
  role: "developer",
  permissions: [
    "vm_read",
    "vm_write",
    "vm_migrate",
    "gitops_read",
    "gitops_write",
    "backup_read",
    "audit_read",
    "ai_run",
  ],
  allowed_namespaces: [],
  extra_permissions: [],
};

test.describe("Developer permissions (no vm_delete)", () => {
  test.beforeEach(async ({ page }) => {
    await installAuthApiMocks(page);
    await page.route("**/api/v1/auth/permissions**", (route) =>
      route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify(developerPermissions),
      }),
    );
    await page.addInitScript(
      ({ key, token, refresh, user, perms }) => {
        sessionStorage.setItem(
          key,
          JSON.stringify({
            state: {
              token,
              refreshToken: refresh,
              user,
              permissions: perms,
              allowedNamespaces: [],
              isAuthenticated: true,
            },
            version: 0,
          }),
        );
      },
      {
        key: "ragnarok-auth",
        token: fakeJwt(),
        refresh: "e2e-refresh",
        user: { ...mockUser, role: "developer" },
        perms: developerPermissions.permissions,
      },
    );
  });

  test("developer does not see delete control on VM list", async ({ page }) => {
    await page.route("**/api/v1/vms**", (route) =>
      route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({
          items: [
            {
              id: "default/demo-vm",
              name: "demo-vm",
              namespace: "default",
              status: "running",
              cpu: 2,
              memory: "4Gi",
            },
          ],
          total: 1,
          page: 1,
          per_page: 50,
          total_pages: 1,
        }),
      }),
    );
    await page.goto("/vms");
    await expect(
      page.getByRole("heading", { name: "Virtual Machines", exact: true }),
    ).toBeVisible();
    await expect(page.getByRole("button", { name: /delete/i })).toHaveCount(0);
  });
});
