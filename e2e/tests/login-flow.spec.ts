// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, loginViaUi } from "../fixtures/mockApi";

test.describe("Login flow (mocked API)", () => {
  test.beforeEach(async ({ page }) => {
    await installAuthApiMocks(page);
  });

  test("successful login redirects to dashboard", async ({ page }) => {
    await loginViaUi(page);
    await expect(page.getByRole("heading", { name: "Dashboard" })).toBeVisible();
  });

  test("submit stays disabled until username and password are filled", async ({ page }) => {
    await page.goto("/login");
    const submit = page.getByRole("button", { name: "Sign in", exact: true });
    await expect(submit).toBeDisabled();
    await page.getByRole("textbox", { name: "Username" }).fill("e2e");
    await expect(submit).toBeDisabled();
    await page.getByRole("textbox", { name: "Password" }).fill("x");
    await expect(submit).toBeEnabled();
  });
});
