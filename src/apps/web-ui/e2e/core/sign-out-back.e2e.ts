// Spec 0013 FR-014: after sign-out, the Back button must not bring back the
// signed-in page from a cache or from the back/forward cache. Uses its own
// user, because signing out ends the session.
import {
  createFreshUser,
  deleteUser,
  signInFresh,
} from "../support/fresh-user";
import { expect, test } from "../support/test-fixture";

test.use({ storageState: { cookies: [], origins: [] } });

test("Back after sign-out shows the login page, never signed-in data", async ({
  page,
  context,
}) => {
  const user = await createFreshUser("back");
  try {
    await signInFresh(context, user.email, user.password);
    await page.goto("/");
    const recent = page.getByRole("heading", {
      name: "Recent programs",
      exact: true,
    });
    await expect(recent).toBeVisible();
    await page.goto("/settings/");
    const profile = page.getByRole("heading", { level: 2, name: "Profile" });
    await expect(profile).toBeVisible();

    await page
      .getByRole("navigation", { name: "Main navigation" })
      .getByRole("button", { name: "Sign out" })
      .click();
    await page
      .getByRole("alertdialog", { name: "Sign out?" })
      .getByRole("button", { name: "Sign out" })
      .click();
    await page.waitForURL((url) => url.pathname === "/login/");

    await page.goBack();
    await page.waitForLoadState("networkidle");

    await expect(profile).toHaveCount(0);
    await expect(recent).toHaveCount(0);
    await expect(page.locator("form input[type=password]")).toBeVisible();
  } finally {
    await deleteUser(user.id);
  }
});
