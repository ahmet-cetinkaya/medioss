// Spec 0016: favorite programs and combined Library favorites view.
import type { Page } from "@playwright/test";
import { expect, test } from "../support/test-fixture";
import { storageStatePath } from "../support/auth";
import { readSeed } from "../support/seed-content";

test.use({ storageState: storageStatePath("member") });

async function showFavorites(page: Page) {
  await page.getByRole("combobox", { name: "Show programs" }).first().click();
  await page.getByRole("option", { name: "Favorites", exact: true }).click();
}

test("favorite a program, view in Library favorites, and unfavorite", async ({
  page,
}) => {
  const seed = readSeed();
  const program = seed.programs.withCover;

  await page.goto(`/program/?id=${program.id}`);

  // Click favorite heart on program page
  const favoriteButton = page.getByRole("button", { name: "Favorite" });
  await favoriteButton.click();

  // Go to Library -> Favorites filter
  await page.goto("/library/");
  await showFavorites(page);

  // Verify favorite programs section shows the program
  const favoriteProgramsRegion = page.getByRole("region", {
    name: "Favorite programs",
  });
  await expect(
    favoriteProgramsRegion.getByRole("link", { name: program.title }),
  ).toBeVisible();

  // Unfavorite via program page
  await page.goto(`/program/?id=${program.id}`);
  await favoriteButton.click();

  // Verify removed from Library favorites
  await page.goto("/library/");
  await showFavorites(page);
  await expect(
    favoriteProgramsRegion.getByRole("heading", {
      name: "No favorite programs yet",
    }),
  ).toBeVisible();
});
