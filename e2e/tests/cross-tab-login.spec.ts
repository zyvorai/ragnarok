import { test, expect } from "@playwright/test";
import { installAuthApiMocks, loginViaUi } from "../fixtures/mockApi";

test.describe("Cross-tab login", () => {
  test("login in one tab authenticates another on the sign-in page", async ({ browser }) => {
    const context = await browser.newContext();
    const pageA = await context.newPage();
    const pageB = await context.newPage();

    await installAuthApiMocks(pageA);
    await installAuthApiMocks(pageB);

    await pageA.goto("/login");
    await pageB.goto("/login");
    await loginViaUi(pageA);

    await expect
      .poll(async () =>
        pageB.evaluate(() => {
          const raw = sessionStorage.getItem("ragnarok-auth");
          if (!raw) return false;
          return Boolean(JSON.parse(raw).state?.isAuthenticated);
        }),
      )
      .toBe(true);

    await expect(pageB).toHaveURL("/", { timeout: 10_000 });
    await expect(pageB.getByText(/signed in from another tab/i)).toBeVisible();

    await context.close();
  });
});
