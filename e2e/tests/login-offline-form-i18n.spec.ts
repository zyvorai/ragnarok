// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, installReadyOffline } from "../fixtures/mockApi";

test.describe("Login offline form i18n", () => {
  test("disables sign-in with Spanish labels when the API is unreachable", async ({
    page,
  }) => {
    await page.addInitScript(() => {
      localStorage.setItem("ragnarok-lang", "es");
    });
    await installAuthApiMocks(page);
    await installReadyOffline(page);

    await page.goto("/login");
    await expect(page.getByText(/api no accesible/i)).toBeVisible();
    await expect(page.getByRole("textbox", { name: /usuario/i })).toBeDisabled();
    await expect(page.getByRole("textbox", { name: /contraseña/i })).toBeDisabled();
    await expect(page.getByRole("button", { name: /iniciar sesión/i })).toBeDisabled();
  });
});
