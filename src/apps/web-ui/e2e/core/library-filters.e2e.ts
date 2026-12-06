// Spec 0014: length and tag filters in the Library, kept in the page address.
import { expectOk, postJson } from "../support/api-client";
import { loginAs, storageStatePath } from "../support/auth";
import { readSeed } from "../support/seed-content";
import { expect, test } from "../support/test-fixture";

test.use({ storageState: storageStatePath("member") });

const TAG_NAME = "Filter e2e";

test("tag and length filters narrow the list, survive a reload and clear", async ({
  page,
}) => {
  const seed = readSeed();
  const [bodyScan, breathFocus] = seed.programs.withCover.meditations;
  const admin = await loginAs("admin");
  const tag = await postJson<{ id: number }>(admin, "/api/meditation/tags", {
    name: TAG_NAME,
  });
  try {
    await expectOk(
      await admin.put(`/api/meditation/meditations/${bodyScan.id}/tags`, {
        data: { tag_ids: [tag.id] },
      }),
      "tag Body Scan",
    );
    const results = page.getByRole("region", { name: "Filtered meditations" });

    await page.goto("/library/");
    await page.getByRole("checkbox", { name: TAG_NAME }).check();
    await expect(
      results.getByRole("link", { name: /^Body Scan/ }),
    ).toBeVisible();
    await expect(
      results.getByRole("link", { name: /^Breath Focus/ }),
    ).toHaveCount(0);

    // The choice is in the address and a reload restores it.
    await expect(page).toHaveURL(new RegExp(`tag=${tag.id}`));
    await page.reload();
    await expect(page.getByRole("checkbox", { name: TAG_NAME })).toBeChecked();
    await expect(
      results.getByRole("link", { name: /^Body Scan/ }),
    ).toBeVisible();

    // A band that holds no seeded meditation shows a named empty state.
    await page.getByRole("combobox", { name: "Filter by length" }).click();
    await page.getByRole("option", { name: "Over 20 min" }).click();
    await expect(
      page.getByRole("heading", { name: "No meditations match these filters" }),
    ).toBeVisible();
    await page.getByRole("button", { name: "Clear filters" }).first().click();
    await expect(results).toHaveCount(0);
    await expect(
      page.getByRole("checkbox", { name: TAG_NAME }),
    ).not.toBeChecked();

    // The 20-second seed meditations are in the shortest band.
    await page.getByRole("combobox", { name: "Filter by length" }).click();
    await page.getByRole("option", { name: "Under 10 min" }).click();
    await expect(
      results.getByRole("link", { name: /^Breath Focus/ }),
    ).toBeVisible();
    expect(breathFocus.name).toBe("Breath Focus");

    // An unknown tag in the address is ignored: the plain Library shows.
    await page.goto("/library/?tag=999999");
    await expect(results).toHaveCount(0);
    await expect(
      page.getByRole("heading", { name: "Morning Calm" }).first(),
    ).toBeVisible();
  } finally {
    await expectOk(
      await admin.delete(`/api/meditation/tags/${tag.id}`),
      "delete the e2e tag",
    );
    await admin.dispose();
  }
});
