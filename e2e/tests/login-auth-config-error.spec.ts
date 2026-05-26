// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import {
  installAuthApiMocks,
  installAuthConfigFailure,
  installOidcEnabledMocks,
} from "../fixtures/mockApi";

test.describe("Login auth config error", () => {
  test("shows config error and recovers after retry", async ({ page }) => {
    await installAuthApiMocks(page);
    await installAuthConfigFailure(page);
    await page.goto("/login");

    await expect(page.getByText(/could not load sign-in options/i)).toBeVisible({
      timeout: 10_000,
    });

    await installOidcEnabledMocks(page);
    await page.getByRole("button", { name: /reload options/i }).click();

    await expect(page.getByRole("link", { name: /continue with oidc/i })).toBeVisible();
    await expect(
      page.getByRole("list", { name: /available sign-in methods/i }),
    ).toContainText("SSO");
  });
});
