// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, loginViaUi } from "../fixtures/mockApi";

test.describe("Logout flow (mocked API)", () => {
  test.beforeEach(async ({ page }) => {
    await installAuthApiMocks(page);
  });

  test("logout returns to login with signed-out banner", async ({ page }) => {
    await loginViaUi(page);
    await expect(page.getByRole("heading", { name: "Overview" })).toBeVisible();

    await page.getByRole("button", { name: /sign out/i }).click();

    await expect(page).toHaveURL(/\/login/);
    await expect(page.getByText(/signed out/i)).toBeVisible();
  });
});
