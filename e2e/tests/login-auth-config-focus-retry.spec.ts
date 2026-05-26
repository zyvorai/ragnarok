// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { test, expect } from "@playwright/test";
import {
  installAuthApiMocks,
  installAuthConfigFailure,
  installOidcEnabledMocks,
} from "../fixtures/mockApi";

test.describe("Login auth config focus retry", () => {
  test("reloads sign-in options when the tab becomes visible after a config error", async ({
    page,
  }) => {
    await installAuthApiMocks(page);
    await installAuthConfigFailure(page);
    await page.goto("/login");

    await expect(page.getByText(/could not load sign-in options/i)).toBeVisible({
      timeout: 10_000,
    });

    await installOidcEnabledMocks(page);
    await page.evaluate(() => {
      document.dispatchEvent(new Event("visibilitychange"));
    });

    await expect(page.getByRole("link", { name: /continue with oidc/i })).toBeVisible({
      timeout: 10_000,
    });
    await expect(page.getByText(/could not load sign-in options/i)).not.toBeVisible();
  });
});
