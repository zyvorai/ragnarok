import { test, expect } from "@playwright/test";
import { installAuthApiMocks, seedAuthenticatedSession } from "../fixtures/mockApi";

test.describe("Zyra rail smoke", () => {
  test.beforeEach(async ({ page }) => {
    await installAuthApiMocks(page);
    await seedAuthenticatedSession(page);
  });

  test("Zyra rail is visible on dashboard", async ({ page }) => {
    await page.goto("/");
    await expect(page.getByRole("complementary", { name: "Zyra assistant" })).toBeVisible();
    await expect(page.getByRole("heading", { name: "Zyra" })).toBeVisible();
  });

  test("navbar Zyra button opens rail", async ({ page }) => {
    await page.goto("/vms");
    const collapse = page.getByRole("button", { name: "Collapse Zyra" });
    if (await collapse.isVisible()) {
      await collapse.click();
    }
    await page.getByRole("button", { name: "Zyra", exact: true }).click();
    await expect(page.getByLabel("Ask Zyra")).toBeVisible();
  });

  test("admin settings shows AI Providers", async ({ page }) => {
    await page.goto("/settings");
    await page.getByRole("button", { name: "Admin" }).click();
    await expect(page.getByText("AI Providers")).toBeVisible();
  });
});
