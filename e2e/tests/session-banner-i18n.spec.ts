// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, seedAuthenticatedSession } from "../fixtures/mockApi";

test.describe("Session expiry banner i18n", () => {
  test("shows Spanish copy when language is Spanish", async ({ page }) => {
    await page.addInitScript(() => {
      localStorage.setItem("ragnarok-lang", "es");
    });
    await installAuthApiMocks(page);
    await seedAuthenticatedSession(page, 240);

    await page.goto("/");
    await expect(page.getByText(/tu sesión caduca/i)).toBeVisible({ timeout: 10_000 });
    await expect(page.getByRole("button", { name: /mantener sesión/i })).toBeVisible();
  });
});
