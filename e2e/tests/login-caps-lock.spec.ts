// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import { installAuthApiMocks } from "../fixtures/mockApi";

test.describe("Login caps lock warning", () => {
  test("shows a warning when Caps Lock is on in the password field", async ({ page }) => {
    await installAuthApiMocks(page);
    await page.goto("/login");

    const password = page.locator("#password");
    await password.focus();
    await password.evaluate((el) => {
      const event = new KeyboardEvent("keydown", { bubbles: true });
      Object.defineProperty(event, "getModifierState", {
        value: (key: string) => key === "CapsLock",
      });
      el.dispatchEvent(event);
      window.dispatchEvent(event);
    });

    await expect(page.getByRole("status").filter({ hasText: /caps lock is on/i })).toBeVisible();
  });
});
