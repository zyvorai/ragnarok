// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, seedAuthenticatedSession } from "../fixtures/mockApi";

/** Mirrors navGroups flat routes for page consistency checks. */
const navRoutes = [
  "/",
  "/metrics",
  "/observability",
  "/incidents",
  "/vms",
  "/vms/create",
  "/platform/templates",
  "/platform/clusters",
  "/platform/backups",
  "/disaster-recovery",
  "/platform/gitops",
  "/networks",
  "/network-policies",
  "/ipam",
  "/storage",
  "/intelligence",
  "/confidential",
  "/security",
  "/plugins",
  "/activity",
  "/api-playground",
  "/settings",
  "/users",
  "/roles",
] as const;

test.describe("Page consistency smoke", () => {
  test.beforeEach(async ({ page }) => {
    await installAuthApiMocks(page);
    await seedAuthenticatedSession(page);
  });

  for (const path of navRoutes) {
    test(`${path} uses shell rhythm without duplicate kickers`, async ({ page }) => {
      await page.goto(path);

      if (path === "/") {
        await expect(page.getByTestId("command-hero")).toBeVisible({ timeout: 15_000 });
        await expect(page.locator(".page-context-bar")).toHaveCount(0);
      } else {
        await expect(page.locator(".page-context-bar")).toBeVisible({ timeout: 15_000 });
        await expect(page.locator(".context-kicker").first()).toBeVisible();
        await expect(page.locator(".overview-section-shell.mb-6 .section-label")).toHaveCount(0);
        await expect(page.locator(".overview-section-shell.mb-6").first()).toBeVisible();
      }

      await expect(page.locator(".glass-card")).toHaveCount(0);
    });
  }

  test("not-found uses secure dark panel", async ({ page }) => {
    await page.goto("/this-route-does-not-exist");
    await expect(page.getByTestId("not-found")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("not-found").locator(".text-gradient")).toHaveCount(0);
  });
});
