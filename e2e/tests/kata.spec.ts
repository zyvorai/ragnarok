// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, seedAuthenticatedSession } from "../fixtures/mockApi";

test.describe("Kata pages", () => {
  test.beforeEach(async ({ page }) => {
    await installAuthApiMocks(page);
    await seedAuthenticatedSession(page);
  });

  test("overview lists RuntimeClasses", async ({ page }) => {
    await page.goto("/");
    await expect(page.getByRole("cell", { name: "kata-qemu" }).first()).toBeVisible();
  });

  for (const [path, heading] of [
    ["/workloads", "Workloads"],
    ["/pools", "Runtime pools"],
    ["/activity", "Activity"],
    ["/settings", "Settings"],
    ["/users", "Users"],
    ["/roles", "Roles"],
  ]) {
    test(`${path} renders`, async ({ page }) => {
      const errors: string[] = [];
      page.on("pageerror", (e) => errors.push(e.message));
      await page.goto(path);
      await expect(page.getByRole("heading", { level: 1, name: new RegExp(heading) })).toBeVisible();
      expect(errors).toEqual([]);
    });
  }
});
