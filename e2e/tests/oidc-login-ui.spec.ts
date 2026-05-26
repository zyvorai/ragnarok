// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, installOidcEnabledMocks } from "../fixtures/mockApi";

test.describe("OIDC login UI", () => {
  test("shows SSO link when OIDC is enabled", async ({ page }) => {
    await installAuthApiMocks(page);
    await installOidcEnabledMocks(page);
    await page.goto("/login");
    await expect(page.getByRole("link", { name: /continue with oidc/i })).toBeVisible();
  });
});
