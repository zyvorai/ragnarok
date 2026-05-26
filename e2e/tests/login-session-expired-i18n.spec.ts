// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";

test.describe("Login session expired i18n", () => {
  test("shows Spanish session expired banner from query", async ({ page }) => {
    await page.addInitScript(() => {
      localStorage.setItem("ragnarok-lang", "es");
    });
    await page.goto("/login?reason=session_expired");
    await expect(
      page.getByRole("status").filter({ hasText: /sesión caducada/i }),
    ).toBeVisible();
    await expect(page.getByText(/tu sesión ha finalizado/i)).toBeVisible();
  });
});
