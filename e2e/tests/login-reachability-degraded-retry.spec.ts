// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import {
  installAuthApiMocks,
  installReadyDegraded,
  installReadyOnline,
} from "../fixtures/mockApi";

test.describe("Login reachability degraded retry", () => {
  test("rechecks API status when the tab becomes visible after degraded", async ({ page }) => {
    await installAuthApiMocks(page);
    await installReadyDegraded(page);
    await page.goto("/login");
    await expect(page.getByText(/api degraded/i)).toBeVisible({ timeout: 10_000 });

    await installReadyOnline(page);
    await page.evaluate(() => {
      document.dispatchEvent(new Event("visibilitychange"));
    });

    await expect(page.getByText(/api reachable/i)).toBeVisible({ timeout: 10_000 });
    await expect(page.getByText(/dependencies are unhealthy/i)).not.toBeVisible();
  });
});
