// Managing tags from a program's detail starts from the tags the meditation
// already has, so saving keeps them.
import { getAllItems, newApi, postJson } from "../support/api-client";
import { storageStatePath } from "../support/auth";
import { readSeed } from "../support/seed-content";
import { expect, test } from "../support/test-fixture";

type Tag = { id: number; name: string };
type LibraryRow = { id: number; tags?: Tag[] };

test.use({ storageState: storageStatePath("admin") });

test("tags set from a program's detail keep the earlier tags", async ({
  page,
}) => {
  const stamp = Date.now();
  const { withCover } = readSeed().programs;
  const meditation = withCover.meditations[0];
  const admin = await newApi(storageStatePath("admin"));
  const kept = await postJson<Tag>(admin, "/api/meditation/tags", {
    name: `Kept ${stamp}`,
  });
  const added = await postJson<Tag>(admin, "/api/meditation/tags", {
    name: `Added ${stamp}`,
  });
  try {
    await admin.put(`/api/meditation/meditations/${meditation.id}/tags`, {
      data: { tag_ids: [kept.id] },
    });

    await page.goto(`/admin/meditations/${withCover.id}/`);
    await page
      .getByRole("button", { name: `Actions for ${meditation.name}` })
      .click();
    await page.getByRole("menuitem", { name: "Manage tags" }).click();
    const dialog = page.getByRole("dialog");
    await expect(
      dialog.getByRole("checkbox", { name: kept.name }),
    ).toBeChecked();
    await dialog.getByRole("checkbox", { name: added.name }).check();
    await dialog.getByRole("button", { name: "Save" }).click();
    await expect(dialog).toBeHidden();

    const library = await getAllItems<LibraryRow>(
      admin,
      `/api/meditation/library?q=${encodeURIComponent(meditation.name)}`,
    );
    const saved = library.find((row) => row.id === meditation.id);
    expect(saved?.tags?.map((tag) => tag.name).sort()).toEqual(
      [added.name, kept.name].sort(),
    );
  } finally {
    await admin.delete(`/api/meditation/tags/${kept.id}`);
    await admin.delete(`/api/meditation/tags/${added.id}`);
    await admin.dispose();
  }
});
