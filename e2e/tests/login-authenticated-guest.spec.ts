// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, seedAuthenticatedSession } from "../fixtures/mockApi";

test.describe("Authenticated guest route", () => {
  test("redirects signed-in users away from the login page", async ({ page }) => {
    await installAuthApiMocks(page);
    await seedAuthenticatedSession(page);

    await page.goto("/login");
    await expect(page).toHaveURL("/", { timeout: 10_000 });
    await expect(page.getByRole("heading", { name: "Dashboard" })).toBeVisible();
    await expect(page.getByText(/already signed in/i)).toBeVisible();
  });
});
