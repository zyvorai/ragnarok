// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, installDelayedOidcAuthConfig } from "../fixtures/mockApi";

test.describe("Login auth methods loading", () => {
  test("shows loading then OIDC when config arrives late", async ({ page }) => {
    await installAuthApiMocks(page);
    await installDelayedOidcAuthConfig(page, 800);
    await page.goto("/login");

    await expect(page.getByText(/loading sign-in options/i)).toBeVisible();
    await expect(page.getByRole("link", { name: /continue with oidc/i })).toBeVisible({
      timeout: 10_000,
    });
    await expect(page.getByText(/loading sign-in options/i)).not.toBeVisible();
  });
});
