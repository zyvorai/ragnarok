// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import {
  installAuthApiMocks,
  installRefreshFailure,
  seedAuthenticatedSession,
} from "../fixtures/mockApi";

test.describe("Session extend", () => {
  test("shows expiry banner and toast when refresh fails", async ({ page }) => {
    await installAuthApiMocks(page);
    await installRefreshFailure(page);
    await seedAuthenticatedSession(page, 120);

    await page.goto("/");
    await expect(page.getByText(/session expires in/i)).toBeVisible({ timeout: 10_000 });

    await page.getByRole("button", { name: /stay signed in/i }).click();
    await expect(page.getByText(/could not extend your session/i)).toBeVisible();
  });
});
