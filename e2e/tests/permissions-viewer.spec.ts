// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, mockUser, fakeJwt } from "../fixtures/mockApi";

const viewerPermissions = {
  role: "viewer",
  permissions: ["vm_read", "gitops_read", "backup_read", "audit_read"],
  allowed_namespaces: ["team-a"],
  extra_permissions: [],
};

test.describe("Permission-aware shell (viewer)", () => {
  test.beforeEach(async ({ page }) => {
    await installAuthApiMocks(page);
    await page.route("**/api/v1/auth/permissions**", (route) =>
      route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify(viewerPermissions),
      }),
    );
    await page.addInitScript(
      ({ key, token, refresh, user }) => {
        sessionStorage.setItem(
          key,
          JSON.stringify({
            state: {
              token,
              refreshToken: refresh,
              user,
              permissions: ["vm_read", "gitops_read", "backup_read", "audit_read"],
              allowedNamespaces: ["team-a"],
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
        user: { ...mockUser, role: "viewer", username: "viewer" },
      },
    );
  });

  test("viewer does not see Create VM on VM list", async ({ page }) => {
    await page.goto("/vms");
    await expect(
      page.getByRole("heading", { name: "Virtual Machines", exact: true }),
    ).toBeVisible();
    await expect(page.getByRole("link", { name: "Create VM" })).toHaveCount(0);
  });

  test("viewer sees namespace scope banner", async ({ page }) => {
    await page.goto("/vms");
    await expect(page.getByText(/Namespace scope:/i)).toBeVisible();
    await expect(page.getByText("team-a")).toBeVisible();
  });

  test("viewer redirected from create VM route", async ({ page }) => {
    await page.goto("/vms/create");
    await expect(page).toHaveURL("/");
  });
});
