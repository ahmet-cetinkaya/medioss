// The program page shows the program's category as a chip under its title.
import { storageStatePath } from "../support/auth";
import { readSeed, SEED } from "../support/seed-content";
import { expect, test } from "../support/test-fixture";

test.use({ storageState: storageStatePath("member") });

test("the program page shows its category as a chip", async ({ page }) => {
  const { withCover } = readSeed().programs;
  await page.goto(`/program/?id=${withCover.id}`);

  const details = page.getByRole("region", { name: withCover.title });
  await expect(
    details.getByText(`Category: ${SEED.meditationCategories.a}`),
  ).toBeVisible();
});

test("a program without a category shows no chip", async ({ page }) => {
  const { empty } = readSeed().programs;
  await page.goto(`/program/?id=${empty.id}`);

  await expect(page.getByRole("heading", { name: empty.title })).toBeVisible();
  await expect(page.getByText(/^Category:/)).toHaveCount(0);
});
