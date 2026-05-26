// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import {
  installAuthApiMocks,
  installReadyOffline,
  installReadyOnline,
} from "../fixtures/mockApi";

test.describe("Login reachability retry", () => {
  test("rechecks API status when the tab becomes visible after offline", async ({ page }) => {
    await installAuthApiMocks(page);
    await installReadyOffline(page);
    await page.goto("/login");
    await expect(page.getByText(/api unreachable/i)).toBeVisible({ timeout: 10_000 });

    await installReadyOnline(page);
    await page.evaluate(() => {
      document.dispatchEvent(new Event("visibilitychange"));
    });

    await expect(page.getByText(/api reachable/i)).toBeVisible({ timeout: 10_000 });
  });
});
