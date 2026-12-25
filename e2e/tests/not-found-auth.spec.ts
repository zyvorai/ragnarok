// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, seedAuthenticatedSession } from "../fixtures/mockApi";

test.describe("Authenticated 404", () => {
  test.beforeEach(async ({ page }) => {
    await installAuthApiMocks(page);
    await seedAuthenticatedSession(page);
  });

  test("shows not found inside the app shell", async ({ page }) => {
    await page.goto("/this-route-does-not-exist");
    await expect(page.getByRole("heading", { name: /page not found/i })).toBeVisible();
    await expect(page.getByTestId("not-found").getByRole("link", { name: /overview/i })).toBeVisible();
  });
});
