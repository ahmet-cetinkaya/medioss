// An unknown address gets the app's own not-found page with status 404 and a
// way back Home, not the browser's bare error page.
import { storageStatePath } from "../support/auth";
import { expect, test } from "../support/test-fixture";

test.use({ storageState: storageStatePath("member") });

test("an unknown address shows the not-found page with a Home link", async ({
  page,
}) => {
  const response = await page.goto("/does-not-exist/");

  expect(response?.status()).toBe(404);
  await expect(
    page.getByRole("heading", { level: 1, name: "Page not found" }),
  ).toBeVisible();
  await expect(page).toHaveTitle(/Page not found/);
  await page.getByRole("link", { name: "Back to Home" }).click();
  await expect(page).toHaveURL(/\/$/);
});
