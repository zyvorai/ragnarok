// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks } from "../fixtures/mockApi";

test.describe("Login redirect", () => {
  test.beforeEach(async ({ page }) => {
    await installAuthApiMocks(page);
  });

  test("returns to the originally requested page after sign-in", async ({ page }) => {
    await page.goto("/workloads");
    await expect(page).toHaveURL(/\/login/);

    await page.getByRole("textbox", { name: "Username" }).fill("e2e");
    await page.getByRole("textbox", { name: "Password" }).fill("secret");
    await page.getByRole("button", { name: "Sign in", exact: true }).click();

    await expect(page).toHaveURL(/\/workloads/, { timeout: 15_000 });
    await expect(
      page.getByRole("heading", { name: "Workloads", exact: true }),
    ).toBeVisible();
  });

  test("shows auth-required banner with destination label", async ({ page }) => {
    await page.goto("/workloads");
    await expect(
      page.getByRole("status").filter({ hasText: /sign in to access/i }),
    ).toBeVisible();
  });
});
