// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import {
  installAuthApiMocks,
  installOidcEnabledMocks,
  installReadyOffline,
} from "../fixtures/mockApi";

test.describe("Login SSO offline", () => {
  test("disables the SSO link when the API is unreachable", async ({ page }) => {
    await installAuthApiMocks(page);
    await installOidcEnabledMocks(page);
    await installReadyOffline(page);
    await page.goto("/login");

    const sso = page.getByRole("link", { name: /continue with oidc/i });
    await expect(sso).toBeVisible({ timeout: 10_000 });
    await expect(sso).toHaveAttribute("aria-disabled", "true");
    await expect(sso).toHaveAttribute("href", /idp\.example/);
    await expect(sso).toHaveClass(/pointer-events-none/);
  });
});
