// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import {
  fakeJwt,
  installAuthApiMocks,
  installSessionExpiredApi,
  mockUser,
} from "../fixtures/mockApi";

test.describe("Session expired redirect", () => {
  test("redirects to login when refresh fails on an expired token", async ({ page }) => {
    await installAuthApiMocks(page);
    await installSessionExpiredApi(page);

    await page.goto("/login");
    await page.evaluate(
      ({ token, user }) => {
        sessionStorage.setItem(
          "ragnarok-auth",
          JSON.stringify({
            state: {
              token,
              refreshToken: "e2e-refresh-token",
              user,
              permissions: [],
              isAuthenticated: true,
            },
            version: 0,
          }),
        );
      },
      { token: fakeJwt(-60), user: mockUser },
    );

    await Promise.all([
      page.waitForURL(/\/login\?reason=session_expired/, { timeout: 15_000 }),
      page.goto("/workloads"),
    ]);
    await expect(
      page.getByRole("status").filter({ hasText: /session expired/i }),
    ).toBeVisible();
  });
});
