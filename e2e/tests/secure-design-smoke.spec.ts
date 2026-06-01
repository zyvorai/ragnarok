// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, seedAuthenticatedSession } from "../fixtures/mockApi";

const designRoutes = [
  { path: "/", expectTabs: false },
  { path: "/metrics", expectTabs: true },
  { path: "/vms", expectTabs: true },
  { path: "/confidential", expectTabs: true },
  { path: "/platform/templates", expectTabs: true },
  { path: "/observability", expectTabs: true },
  { path: "/incidents", expectTabs: true },
  { path: "/intelligence", expectTabs: true },
  { path: "/activity", expectTabs: true },
  { path: "/settings", expectTabs: true },
] as const;

test.describe("Secure design smoke", () => {
  test.beforeEach(async ({ page }) => {
    await installAuthApiMocks(page);
    await seedAuthenticatedSession(page);
  });

  for (const { path, expectTabs } of designRoutes) {
    test(`${path} renders secure shell tokens`, async ({ page }) => {
      await page.goto(path);

      if (path === "/") {
        await expect(page.getByTestId("command-hero")).toBeVisible({ timeout: 15_000 });
      } else {
        await expect(page.locator(".overview-section-shell").first()).toBeVisible({
          timeout: 15_000,
        });
        await expect(page.locator(".page-context-bar")).toBeVisible();
        await expect(page.locator(".context-kicker").first()).toBeVisible();
        await expect(page.locator(".overview-section-shell.mb-6 .section-label")).toHaveCount(0);
      }

      if (expectTabs) {
        await expect(page.locator("nav .tab-chip").first()).toBeVisible();
      }
    });
  }

  test("navbar uses solid shell class", async ({ page }) => {
    await page.goto("/");
    await expect(page.locator("#app-topnav")).toHaveClass(/navbar-solid/);
  });

  test("main section shell has no backdrop blur", async ({ page }) => {
    await page.goto("/vms");
    const blur = await page.locator(".overview-section-shell").first().evaluate((el) => {
      return window.getComputedStyle(el).backdropFilter;
    });
    expect(blur === "none" || blur === "").toBeTruthy();
  });
});
