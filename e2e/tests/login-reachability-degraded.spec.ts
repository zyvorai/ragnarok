// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, installReadyDegraded } from "../fixtures/mockApi";

test.describe("Login reachability degraded", () => {
  test("shows degraded status and hint when the API is unhealthy", async ({ page }) => {
    await installAuthApiMocks(page);
    await installReadyDegraded(page);
    await page.goto("/login");
    await expect(page.getByText(/api degraded/i)).toBeVisible({ timeout: 10_000 });
    await expect(page.getByText(/dependencies are unhealthy/i)).toBeVisible();
  });
});
