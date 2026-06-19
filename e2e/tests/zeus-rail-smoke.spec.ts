import { test, expect } from "@playwright/test";
import { installAuthApiMocks, seedAuthenticatedSession } from "../fixtures/mockApi";

test.describe("Zeus rail smoke", () => {
  test.beforeEach(async ({ page }) => {
    await installAuthApiMocks(page);
    await seedAuthenticatedSession(page);
  });

  test("Zeus rail is visible on dashboard", async ({ page }) => {
    await page.goto("/");
    await expect(page.getByRole("complementary", { name: "Zeus assistant" })).toBeVisible();
    await expect(page.getByRole("heading", { name: "Zeus" })).toBeVisible();
  });

  test("navbar Zeus button opens rail", async ({ page }) => {
    await page.goto("/vms");
    const collapse = page.getByRole("button", { name: "Collapse Zeus" });
    if (await collapse.isVisible()) {
      await collapse.click();
    }
    await page.getByRole("button", { name: "Zeus", exact: true }).click();
    await expect(page.getByLabel("Ask Zeus")).toBeVisible();
  });

  test("admin settings shows AI Providers", async ({ page }) => {
    await page.goto("/settings");
    await page.getByRole("button", { name: "Admin" }).click();
    await expect(page.getByText("AI Providers")).toBeVisible();
  });
});
