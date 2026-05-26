// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, installReadyOffline } from "../fixtures/mockApi";

test.describe("Login backend status a11y", () => {
  test("exposes API status and retry for screen readers when offline", async ({ page }) => {
    await installAuthApiMocks(page);
    await installReadyOffline(page);
    await page.goto("/login");

    await expect(page.getByRole("status", { name: /api unreachable/i })).toBeVisible();
    await expect(page.getByRole("button", { name: "Retry" })).toBeVisible();
  });
});
