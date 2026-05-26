// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import {
  installAuthApiMocks,
  installReadyDegraded,
  loginViaUi,
} from "../fixtures/mockApi";

test.describe("Login degraded submit", () => {
  test("allows sign-in when the API is degraded but reachable", async ({ page }) => {
    await installAuthApiMocks(page);
    await installReadyDegraded(page);
    await page.goto("/login");
    await expect(page.getByText(/api degraded/i)).toBeVisible({ timeout: 10_000 });

    const submit = page.getByRole("button", { name: "Sign in", exact: true });
    await page.getByRole("textbox", { name: "Username" }).fill("e2e");
    await page.getByRole("textbox", { name: "Password" }).fill("secret");
    await expect(submit).toBeEnabled();
    await submit.click();

    await expect(page.getByRole("heading", { name: "Dashboard" })).toBeVisible({
      timeout: 15_000,
    });
  });

  test("loginViaUi succeeds under degraded readiness", async ({ page }) => {
    await installAuthApiMocks(page);
    await installReadyDegraded(page);
    await loginViaUi(page);
    await expect(page.getByRole("heading", { name: "Dashboard" })).toBeVisible();
  });
});
