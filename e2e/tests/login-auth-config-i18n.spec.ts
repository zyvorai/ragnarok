// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, installAuthConfigFailure } from "../fixtures/mockApi";

test.describe("Login auth config i18n", () => {
  test("shows Spanish config error copy", async ({ page }) => {
    await page.addInitScript(() => {
      localStorage.setItem("ragnarok-lang", "es");
    });
    await installAuthApiMocks(page);
    await installAuthConfigFailure(page);
    await page.goto("/login");

    await expect(page.getByText(/no se pudieron cargar las opciones/i)).toBeVisible({
      timeout: 10_000,
    });
    await expect(page.getByRole("button", { name: /recargar opciones/i })).toBeVisible();
  });
});
