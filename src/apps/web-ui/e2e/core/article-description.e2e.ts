// An article's optional description (up to 300 characters) and its category
// chip: written in the editor, then shown under the title on the list card,
// on Home and in the reading view.
import { newApi, postJson } from "../support/api-client";
import { storageStatePath } from "../support/auth";
import { expect, test } from "../support/test-fixture";
import { articlesAdminMessages as m } from "../../src/lib/screens/articles/articles.messages";

type Id = { id: number };

const DESCRIPTION_MAX_LENGTH = 300;

test.use({ storageState: storageStatePath("admin") });

test("a description written in the editor shows under the title on the card and in the article, with the category as a chip", async ({
  page,
}) => {
  const stamp = Date.now();
  const categoryName = `Described ${stamp}`;
  const title = `Described article ${stamp}`;
  const description = `Why this matters ${stamp}`;
  const admin = await newApi(storageStatePath("admin"));
  await postJson<Id>(admin, "/api/articles/categories", { name: categoryName });
  await admin.dispose();

  await page.goto("/admin/articles/");
  await page.getByRole("button", { name: m.newArticle.en }).click();
  await page.getByLabel(m.titleLabel.en).fill(title);
  await page.getByLabel(m.categoryLabel.en).click();
  await page.getByRole("option", { name: categoryName }).click();
  const field = page.getByLabel(m.descriptionLabel.en);
  await expect(field).toHaveAttribute(
    "maxlength",
    String(DESCRIPTION_MAX_LENGTH),
  );
  await field.fill(`  ${description}  `);
  await page
    .getByLabel(m.bodyLabel.en)
    .fill("Body text that is not the summary.");
  await page.getByRole("button", { name: "Save", exact: true }).click();

  await page.goto("/articles/");
  const card = page
    .getByRole("region", { name: categoryName })
    .getByRole("link", { name: new RegExp(title) });
  await expect(card).toContainText(description);
  await expect(card).not.toContainText("Body text that is not the summary.");
  await expect(card).toContainText(categoryName);
  await expect(card).toHaveAccessibleDescription(
    new RegExp(`Category: ${categoryName}`),
  );

  await card.click();
  const article = page.getByRole("article");
  await expect(article.getByRole("heading", { name: title })).toBeVisible();
  await expect(article.getByText(description, { exact: true })).toBeVisible();
  await expect(article).toContainText(categoryName);
});

test("an article without a description falls back to the start of its text", async ({
  page,
}) => {
  const stamp = Date.now();
  const categoryName = `Plain ${stamp}`;
  const title = `Plain article ${stamp}`;
  const admin = await newApi(storageStatePath("admin"));
  const category = await postJson<Id>(admin, "/api/articles/categories", {
    name: categoryName,
  });
  await postJson(admin, "/api/articles/articles", {
    title,
    category_id: category.id,
    body: "Only a body here.",
  });
  await admin.dispose();

  await page.goto("/articles/");
  const card = page
    .getByRole("region", { name: categoryName })
    .getByRole("link", { name: new RegExp(title) });
  await expect(card).toContainText("Only a body here.");
});

test("the server refuses a description over the limit", async () => {
  const stamp = Date.now();
  const admin = await newApi(storageStatePath("admin"));
  const category = await postJson<Id>(admin, "/api/articles/categories", {
    name: `Limit ${stamp}`,
  });
  const article = (description: string) =>
    admin.post("/api/articles/articles", {
      data: {
        title: `Limit article ${stamp}`,
        category_id: category.id,
        description,
        body: "Body",
      },
    });

  const atLimit = await article("a".repeat(DESCRIPTION_MAX_LENGTH));
  expect(atLimit.status()).toBe(201);
  const overLimit = await article("a".repeat(DESCRIPTION_MAX_LENGTH + 1));
  expect(overLimit.status()).toBe(400);
  await admin.dispose();
});
