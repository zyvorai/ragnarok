// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, installLdapOidcMocks } from "../fixtures/mockApi";

test.describe("LDAP and OIDC login UI", () => {
  test("shows LDAP hint and SSO link when both are enabled", async ({ page }) => {
    await installAuthApiMocks(page);
    await installLdapOidcMocks(page);
    await page.goto("/login");
    await expect(page.getByText(/ldap directory accounts/i)).toBeVisible();
    await expect(page.getByRole("link", { name: /continue with oidc/i })).toBeVisible();
  });
});
