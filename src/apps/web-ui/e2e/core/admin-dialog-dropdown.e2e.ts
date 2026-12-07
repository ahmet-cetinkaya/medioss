// A dropdown inside a dialog: choosing a category in the Edit program dialog
// saves it (the dropdown list opens above the dialog and keeps focus there).
import { newApi, postJson, postMultipart } from "../support/api-client";
import { storageStatePath } from "../support/auth";
import { expect, test } from "../support/test-fixture";

type Id = { id: number };
type ProgramRecord = { id: number; category_id: number | null };

test.use({ storageState: storageStatePath("admin") });

test("the Edit program dialog moves a program to the chosen category", async ({
  page,
}) => {
  const stamp = Date.now();
  const title = `Dialog ${stamp}`;
  const target = `Dialog category ${stamp}`;
  const admin = await newApi(storageStatePath("admin"));
  const category = await postJson<Id>(admin, "/api/meditation/categories", {
    name: target,
  });
  const program = await postMultipart<Id>(admin, "/api/meditation/programs", {
    title,
  });

  try {
    await page.goto("/admin/meditations/");
    await page
      .getByRole("button", { name: `More actions for ${title}` })
      .click();
    await page.getByRole("menuitem", { name: "Edit program" }).click();
    const dialog = page.getByRole("dialog", { name: "Edit program" });
    await dialog
      .getByRole("combobox", { name: "Meditation categories" })
      .click();
    await page.getByRole("option", { name: target }).click();
    await expect(
      dialog.getByRole("combobox", { name: "Meditation categories" }),
    ).toHaveText(target);
    await dialog.getByRole("button", { name: "Save" }).click();
    await expect(dialog).toHaveCount(0);

    const saved = await admin.get(`/api/meditation/programs/${program.id}`);
    expect(((await saved.json()) as ProgramRecord).category_id).toBe(
      category.id,
    );
  } finally {
    await admin.delete(`/api/meditation/programs/${program.id}`);
    await admin.delete(`/api/meditation/categories/${category.id}`);
    await admin.dispose();
  }
});
