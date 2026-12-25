// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, loginViaUi } from "../fixtures/mockApi";

test.describe("Cross-tab logout", () => {
  test("logout in one tab signs out another", async ({ browser }) => {
    const context = await browser.newContext();
    const pageA = await context.newPage();
    const pageB = await context.newPage();

    await installAuthApiMocks(pageA);
    await installAuthApiMocks(pageB);

    await pageA.goto("/login");
    await pageB.goto("/login");
    await loginViaUi(pageA);

    await expect
      .poll(async () =>
        pageB.evaluate(() => {
          const raw = sessionStorage.getItem("ragnarok-auth");
          if (!raw) return false;
          return Boolean(JSON.parse(raw).state?.isAuthenticated);
        }),
      )
      .toBe(true);

    await pageB.goto("/");
    await expect(pageA.getByRole("heading", { name: "Overview" })).toBeVisible();
    await expect(pageB.getByRole("heading", { name: "Overview" })).toBeVisible();

    await pageB.getByRole("button", { name: /sign out/i }).click();
    await expect(pageB).toHaveURL(/\/login/);

    await expect(pageA).toHaveURL(/\/login/, { timeout: 10_000 });
    await expect
      .poll(async () =>
        pageA.evaluate(() => {
          const raw = sessionStorage.getItem("ragnarok-auth");
          if (!raw) return true;
          return !JSON.parse(raw).state?.isAuthenticated;
        }),
      )
      .toBe(true);

    await context.close();
  });
});
