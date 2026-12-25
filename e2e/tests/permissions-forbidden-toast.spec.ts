// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, mockUser, fakeJwt } from "../fixtures/mockApi";

test.describe("403 forbidden toast", () => {
  test.beforeEach(async ({ page }) => {
    await installAuthApiMocks(page);
    await page.addInitScript(
      ({ key, token, refresh, user }) => {
        sessionStorage.setItem(
          key,
          JSON.stringify({
            state: {
              token,
              refreshToken: refresh,
              user,
              permissions: ["kata_read"],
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
        user: { ...mockUser, role: "viewer" },
      },
    );
  });

  test("shows toast when API returns 403", async ({ page }) => {
    await page.route("**/api/v1/kata/workloads**", (route) => {
      if (route.request().method() === "GET") {
        return route.fulfill({
          status: 403,
          contentType: "application/json",
          body: JSON.stringify({ message: "Forbidden: kata_write required" }),
        });
      }
      return route.continue();
    });
    await page.goto("/workloads");
    await expect(page.getByText(/Forbidden|kata_write required/i).first()).toBeVisible({
      timeout: 10_000,
    });
  });
});
