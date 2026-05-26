// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, installReadyDegraded } from "../fixtures/mockApi";

test.describe("Login degraded i18n", () => {
  test("shows Spanish degraded status and hint", async ({ page }) => {
    await page.addInitScript(() => {
      localStorage.setItem("ragnarok-lang", "es");
    });
    await installAuthApiMocks(page);
    await installReadyDegraded(page);
    await page.goto("/login");

    await expect(page.getByRole("status", { name: /api degradada/i })).toBeVisible({
      timeout: 10_000,
    });
    await expect(page.getByText(/dependencias no están sanas/i)).toBeVisible();
    await expect(page.getByRole("button", { name: /reintentar/i })).toBeVisible();
  });
});
