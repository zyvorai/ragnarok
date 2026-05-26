// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, installReadyOffline } from "../fixtures/mockApi";

test.describe("Login offline form", () => {
  test("disables sign-in when the API is unreachable", async ({ page }) => {
    await installAuthApiMocks(page);
    await installReadyOffline(page);

    await page.goto("/login");
    await expect(page.getByText(/api unreachable/i)).toBeVisible();
    await expect(page.getByRole("textbox", { name: "Username" })).toBeDisabled();
    await expect(page.getByRole("textbox", { name: "Password" })).toBeDisabled();
    await expect(page.getByRole("button", { name: "Sign in", exact: true })).toBeDisabled();
  });
});
