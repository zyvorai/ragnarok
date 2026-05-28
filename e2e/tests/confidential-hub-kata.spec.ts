// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

import { test, expect } from "@playwright/test";
import { installAuthApiMocks, mockUser, fakeJwt } from "../fixtures/mockApi";

test.describe("Confidential Hub Kata (K3 + K12)", () => {
  test.beforeEach(async ({ page }) => {
    await installAuthApiMocks(page);
    await page.addInitScript(
      ({ key, token, refresh, user }) => {
        sessionStorage.setItem(
          key,
          JSON.stringify({
            state: {
              token,
              refreshToken: refresh,
              user,
              permissions: ["vm_read", "vm_write", "cluster_manage"],
              allowedNamespaces: [],
              isAuthenticated: true,
            },
            version: 0,
          }),
        );
      },
      {
        key: "ragnarok-auth",
        token: fakeJwt(),
        refresh: "e2e-refresh",
        user: mockUser,
      },
    );
  });

  test("K3 template picker applies pool and image", async ({ page }) => {
    await page.goto("/confidential");
    await expect(page.getByRole("heading", { name: /Confidential computing/i })).toBeVisible();
    await expect(page.getByText("K3 template")).toBeVisible();

    await page.locator("select").first().selectOption("sev-snp");
    await expect(page.getByText(/Applied template SEV-SNP/i)).toBeVisible();
    await expect(page.locator('input[placeholder="runtime pool"]')).toHaveValue(
      "pool-standard-confidential-snp",
    );
    await expect(page.locator('input[placeholder="primary container image"]')).toHaveValue(
      "busybox:1.36",
    );
  });

  test("K12 init-data dry-run shows valid policy", async ({ page }) => {
    await page.goto("/confidential");
    await expect(page.getByText(/Kata init-data & agent policy \(K12\)/i)).toBeVisible();
    await page.getByRole("button", { name: /Dry-run validate/i }).click();
    await expect(page.getByText("Policy valid", { exact: true })).toBeVisible({ timeout: 10_000 });
    await expect(page.getByText("Policy hash: sha256:e2e")).toBeVisible();
  });
});
