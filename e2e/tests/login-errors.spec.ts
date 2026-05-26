// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks } from "../fixtures/mockApi";

test.describe("Login errors (mocked API)", () => {
  test.beforeEach(async ({ page }) => {
    await installAuthApiMocks(page);
  });

  test("shows invalid credentials message on 401", async ({ page }) => {
    await page.route("**/api/v1/auth/login**", (route) => {
      if (route.request().method() !== "POST") {
        return route.continue();
      }
      return route.fulfill({
        status: 401,
        contentType: "application/json",
        body: JSON.stringify({ error: "Invalid username or password" }),
      });
    });

    await page.goto("/login");
    await page.getByRole("textbox", { name: "Username" }).fill("e2e");
    await page.getByRole("textbox", { name: "Password" }).fill("bad");
    await page.getByRole("button", { name: "Sign in", exact: true }).click();

    await expect(page.getByRole("alert")).toContainText(/invalid username or password/i);
    await expect(page).toHaveURL(/\/login/);
  });
});
