// Spec 0016 US4/US5: favorite an article and list only the favorites.
import type { Page } from "@playwright/test";
import { newApi, postJson } from "../support/api-client";
import { storageStatePath } from "../support/auth";
import { expect, test } from "../support/test-fixture";

type Id = { id: number };

test.use({ storageState: storageStatePath("member") });

async function createArticles(stamp: number): Promise<number[]> {
  const admin = await newApi(storageStatePath("admin"));
  const category = await postJson<Id>(admin, "/api/articles/categories", {
    name: `Favorites ${stamp}`,
  });
  const ids: number[] = [];
  for (const title of [`Kept ${stamp}`, `Skipped ${stamp}`]) {
    const article = await postJson<Id>(admin, "/api/articles/articles", {
      title,
      category_id: category.id,
      body: "Body",
    });
    ids.push(article.id);
  }
  await admin.dispose();
  return ids;
}

async function showFavorites(page: Page) {
  await page
    .getByRole("combobox", { name: "Article category" })
    .first()
    .click();
  await page.getByRole("option", { name: "Favorites", exact: true }).click();
}

test("favorite an article, list only favorites, and unfavorite", async ({
  page,
}) => {
  const stamp = Date.now();
  const [keptId] = await createArticles(stamp);
  const main = page.getByRole("main");

  await page.goto(`/articles/${keptId}/`);
  const heart = page.getByRole("button", { name: "Favorite" });
  const added = page.waitForResponse(
    (response) =>
      response.url().includes(`/api/articles/articles/${keptId}/favorite`) &&
      response.request().method() === "PUT" &&
      response.status() === 204,
  );
  await heart.click();
  await added;
  await expect(heart).toHaveAttribute("aria-pressed", "true");

  await page.goto("/articles/");
  await expect(main.getByText(`Skipped ${stamp}`)).toBeVisible();
  await showFavorites(page);
  await expect(page).toHaveURL(/\?favorites=1/);
  await expect(main.getByText(`Kept ${stamp}`)).toBeVisible();
  await expect(main.getByText(`Skipped ${stamp}`)).toHaveCount(0);
  // A favorited card carries a heart; it is named for screen readers.
  await expect(
    main.getByRole("link", { name: new RegExp(`Kept ${stamp}`) }),
  ).toContainText("Favorite");

  // The choice is in the address, so a reload keeps it.
  await page.reload();
  await expect(main.getByText(`Kept ${stamp}`)).toBeVisible();
  await expect(main.getByText(`Skipped ${stamp}`)).toHaveCount(0);

  // Favorites and a category are two choices of one dropdown: picking the
  // category leaves the favorites view.
  await page
    .getByRole("combobox", { name: "Article category" })
    .first()
    .click();
  await page.getByRole("option", { name: `Favorites ${stamp}` }).click();
  await expect(page).toHaveURL(/\?category=\d+$/);
  await expect(main.getByText(`Skipped ${stamp}`)).toBeVisible();

  await page.goto(`/articles/${keptId}/`);
  await expect(heart).toHaveAttribute("aria-pressed", "true");
  const removed = page.waitForResponse(
    (response) =>
      response.url().includes(`/api/articles/articles/${keptId}/favorite`) &&
      response.request().method() === "DELETE" &&
      response.status() === 204,
  );
  await heart.click();
  await removed;
  await expect(heart).toHaveAttribute("aria-pressed", "false");
});

test("the favorites view says so when no article is a favorite", async ({
  page,
}) => {
  await page.goto("/articles/?favorites=1");
  await expect(
    page.getByRole("heading", { name: "No favorite articles yet" }),
  ).toBeVisible();
});
