// The admin forms use the shared dropdown (shadcn-svelte Select): choosing an
// option in the article editor changes the saved category.
import { newApi, postJson } from "../support/api-client";
import { storageStatePath } from "../support/auth";
import { expect, test } from "../support/test-fixture";

type Id = { id: number };
type ArticleRecord = { id: number; category_id: number };

test.use({ storageState: storageStatePath("admin") });

test("the article editor moves an article to the chosen category", async ({
  page,
}) => {
  const stamp = Date.now();
  const title = `Move ${stamp}`;
  const target = `Target ${stamp}`;
  const admin = await newApi(storageStatePath("admin"));
  const first = await postJson<Id>(admin, "/api/articles/categories", {
    name: `Origin ${stamp}`,
  });
  const second = await postJson<Id>(admin, "/api/articles/categories", {
    name: target,
  });
  const article = await postJson<Id>(admin, "/api/articles/articles", {
    title,
    category_id: first.id,
    body: "Body",
  });

  await page.goto("/admin/articles/");
  await page.getByRole("button", { name: `Edit ${title}` }).click();
  await page.getByRole("combobox", { name: "Category" }).click();
  await page.getByRole("option", { name: target }).click();
  await page.getByRole("button", { name: "Save" }).click();
  await expect(page.getByText("Article saved")).toBeVisible();

  const saved = await admin.get(`/api/articles/articles/${article.id}`);
  expect(((await saved.json()) as ArticleRecord).category_id).toBe(second.id);
  await admin.dispose();
});
