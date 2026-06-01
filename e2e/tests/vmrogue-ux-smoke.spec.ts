// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, seedAuthenticatedSession } from "../fixtures/mockApi";

test.describe("VMRogue UX shell smoke", () => {
  test.beforeEach(async ({ page }) => {
    await installAuthApiMocks(page);
    await seedAuthenticatedSession(page);
  });

  test("finder sidebar toggle is visible", async ({ page }) => {
    await page.goto("/");
    await expect(page.getByRole("button", { name: "Toggle finder sidebar" })).toBeVisible();
    await expect(page.locator(".finder-sidebar")).toBeAttached();
  });

  test("browse menu opens and filters pages", async ({ page }) => {
    await page.goto("/");
    await page.getByRole("button", { name: "Browse", exact: true }).click();
    await expect(page.locator(".browse-mega-panel")).toBeVisible();
    await page.locator(".browse-filter-input").fill("metrics");
    await expect(page.locator(".browse-link").filter({ hasText: "Metrics" })).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.locator(".browse-mega-panel")).toHaveCount(0);
  });

  test("page context bar on non-home routes", async ({ page }) => {
    await page.goto("/vms");
    await expect(page.locator(".page-context-bar")).toBeVisible();
    await expect(page.locator(".context-kicker")).toContainText("Infrastructure");
  });

  test("dashboard command hero visible on home", async ({ page }) => {
    await page.goto("/");
    await expect(page.getByTestId("command-hero")).toBeVisible();
    await expect(page.getByTestId("priority-panel")).toBeVisible();
  });

  test("copilot drawer opens from top bar", async ({ page }) => {
    await page.goto("/");
    await page.getByRole("button", { name: "Copilot", exact: true }).click();
    await expect(page.getByRole("dialog", { name: "Ops Copilot" })).toBeVisible();
  });
});
