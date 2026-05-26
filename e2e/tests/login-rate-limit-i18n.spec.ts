// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, installLoginRateLimit } from "../fixtures/mockApi";

test.describe("Login rate limit i18n", () => {
  test("shows Spanish rate-limit copy and countdown", async ({ page }) => {
    await page.addInitScript(() => {
      localStorage.setItem("ragnarok-lang", "es");
    });
    await installAuthApiMocks(page);
    await installLoginRateLimit(page, 5);

    await page.goto("/login");
    await page.getByRole("textbox", { name: /usuario/i }).fill("e2e");
    await page.getByRole("textbox", { name: /contraseña/i }).fill("wrong");
    await page.getByRole("button", { name: /iniciar sesión/i }).click();

    await expect(page.getByRole("alert")).toContainText(/demasiados intentos/i);
    await expect(page.getByText(/puedes intentarlo de nuevo en \d+ segundos/i)).toBeVisible();
  });
});
