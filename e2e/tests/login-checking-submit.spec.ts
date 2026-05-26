// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, installDelayedReady } from "../fixtures/mockApi";

test.describe("Login checking submit", () => {
  test("keeps sign-in disabled until API readiness is known", async ({ page }) => {
    await installAuthApiMocks(page);
    await installDelayedReady(page, 900);
    await page.goto("/login");

    await expect(page.getByRole("status", { name: /checking api connection/i })).toBeVisible();
    const submit = page.getByRole("button", { name: "Sign in", exact: true });
    await page.getByRole("textbox", { name: "Username" }).fill("e2e");
    await page.getByRole("textbox", { name: "Password" }).fill("secret");
    await expect(submit).toBeDisabled();

    await expect(page.getByRole("status", { name: /api reachable/i })).toBeVisible({
      timeout: 10_000,
    });
    await expect(submit).toBeEnabled();
  });
});
