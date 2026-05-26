// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, installLdapEnabledMocks } from "../fixtures/mockApi";

test.describe("LDAP login UI", () => {
  test("shows LDAP hint when directory auth is enabled", async ({ page }) => {
    await installAuthApiMocks(page);
    await installLdapEnabledMocks(page);
    await page.goto("/login");
    await expect(page.getByText(/ldap directory accounts/i)).toBeVisible();
  });
});
