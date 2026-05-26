// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import {
  installAuthApiMocks,
  REMEMBER_FLAG_KEY,
  REMEMBER_USERNAME_KEY,
} from "../fixtures/mockApi";

test.describe("Remember username", () => {
  test.beforeEach(async ({ page }) => {
    await installAuthApiMocks(page);
  });

  test("persists username in localStorage when checked", async ({ page }) => {
    await page.goto("/login");
    await page.getByRole("textbox", { name: "Username" }).fill("saved-user");
    await page.getByRole("checkbox", { name: /remember username/i }).check();

    await expect
      .poll(async () =>
        page.evaluate(
          ([flagKey, userKey]) => ({
            flag: localStorage.getItem(flagKey),
            username: localStorage.getItem(userKey),
          }),
          [REMEMBER_FLAG_KEY, REMEMBER_USERNAME_KEY] as const,
        ),
      )
      .toEqual({ flag: "1", username: "saved-user" });
  });

  test("restores username after reload", async ({ page }) => {
    await page.addInitScript(
      ([flagKey, userKey]) => {
        localStorage.setItem(flagKey, "1");
        localStorage.setItem(userKey, "saved-user");
      },
      [REMEMBER_FLAG_KEY, REMEMBER_USERNAME_KEY] as const,
    );

    await page.goto("/login");
    await expect(page.getByRole("textbox", { name: "Username" })).toHaveValue("saved-user");
    await expect(page.getByRole("checkbox", { name: /remember username/i })).toBeChecked();
  });
});
