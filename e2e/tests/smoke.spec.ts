import { test, expect } from "@playwright/test";

test.describe("Ragnarok smoke", () => {
  test("login page loads", async ({ page }) => {
    await page.goto("/login");
    await expect(page.getByRole("heading", { name: /Ragnarok/i })).toBeVisible();
    await expect(page.getByLabel(/username/i)).toBeVisible();
  });

  test("dashboard requires auth", async ({ page }) => {
    await page.goto("/");
    await expect(page).toHaveURL(/login/);
  });

  test("platform route redirects unauthenticated users", async ({ page }) => {
    await page.goto("/platform/templates");
    await expect(page).toHaveURL(/login/);
  });
});
