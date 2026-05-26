// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, installLoginRateLimit } from "../fixtures/mockApi";

test.describe("Login rate limit (mocked API)", () => {
  test("shows countdown after HTTP 429", async ({ page }) => {
    await installAuthApiMocks(page);
    await installLoginRateLimit(page, 5);

    await page.goto("/login");
    await page.getByRole("textbox", { name: "Username" }).fill("e2e");
    await page.getByRole("textbox", { name: "Password" }).fill("wrong");
    await page.getByRole("button", { name: "Sign in", exact: true }).click();

    await expect(page.getByRole("alert")).toContainText(/too many sign-in attempts/i);
    await expect(page.getByText(/you can try again in \d+ seconds/i)).toBeVisible();
    await expect(page).toHaveURL(/\/login/);
  });
});
