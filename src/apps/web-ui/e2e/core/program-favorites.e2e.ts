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
  const putResponse = page.waitForResponse(
    (response) =>
      response
        .url()
        .includes(`/api/meditation/programs/${program.id}/favorite`) &&
      response.status() === 204 &&
      response.request().method() === "PUT",
  );
  await favoriteButton.click();
  await putResponse;
  await expect(favoriteButton).toHaveAttribute("aria-pressed", "true");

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

  // Verify favorite meditations section shows its empty state ("No favorites yet")
  const favoriteMeditationsRegion = page.getByRole("region", {
    name: "Favorite meditations",
  });
  await expect(
    favoriteMeditationsRegion.getByRole("heading", {
      name: "No favorites yet",
    }),
  ).toBeVisible();

  // Unfavorite via program page
  await page.goto(`/program/?id=${program.id}`);
  const deleteResponse = page.waitForResponse(
    (response) =>
      response
        .url()
        .includes(`/api/meditation/programs/${program.id}/favorite`) &&
      response.status() === 204 &&
      response.request().method() === "DELETE",
  );
  await favoriteButton.click();
  await deleteResponse;
  await expect(favoriteButton).toHaveAttribute("aria-pressed", "false");

  // Verify removed from Library favorites
  await page.goto("/library/");
  await showFavorites(page);
  await expect(
    favoriteProgramsRegion.getByRole("heading", {
      name: "No favorite programs yet",
    }),
  ).toBeVisible();
});
