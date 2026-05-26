// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import {
  installAuthApiMocks,
  installRefreshFailure,
  seedAuthenticatedSession,
} from "../fixtures/mockApi";

test.describe("Session focus refresh failure", () => {
  test("stays signed in when focus refresh fails", async ({ page }) => {
    await installAuthApiMocks(page);
    await installRefreshFailure(page);
    await seedAuthenticatedSession(page, 480);

    await page.goto("/");
    await expect(page.getByRole("heading", { name: "Dashboard" })).toBeVisible();

    const tokenBefore = await page.evaluate(() => {
      const raw = sessionStorage.getItem("ragnarok-auth");
      return raw ? (JSON.parse(raw).state?.token as string) : null;
    });

    await page.evaluate(() => {
      window.dispatchEvent(new Event("focus"));
    });

    await expect(page).toHaveURL("/");
    await expect(page.getByRole("heading", { name: "Dashboard" })).toBeVisible();

    const tokenAfter = await page.evaluate(() => {
      const raw = sessionStorage.getItem("ragnarok-auth");
      return raw ? (JSON.parse(raw).state?.token as string) : null;
    });
    expect(tokenAfter).toBe(tokenBefore);
  });
});
