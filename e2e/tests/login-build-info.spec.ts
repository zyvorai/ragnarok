import { test, expect } from "@playwright/test";
import { installAuthApiMocks } from "../fixtures/mockApi";

test.describe("Login build info", () => {
  test("shows the application version on the sign-in page", async ({ page }) => {
    await installAuthApiMocks(page);
    await page.goto("/login");
    await expect(page.getByText(/ragnarok v\d+\.\d+/i)).toBeVisible();
  });
});
