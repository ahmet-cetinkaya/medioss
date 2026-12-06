// The Articles list: the category dropdown and the search sit in the shell
// header, like the Library's, and narrow the list.
import { newApi, postJson } from "../support/api-client";
import { storageStatePath } from "../support/auth";
import { expect, test } from "../support/test-fixture";

type Id = { id: number };

test.use({ storageState: storageStatePath("admin") });

async function createArticle(
  title: string,
  categoryName: string,
): Promise<void> {
  const admin = await newApi(storageStatePath("admin"));
  const category = await postJson<Id>(admin, "/api/articles/categories", {
    name: categoryName,
  });
  await postJson(admin, "/api/articles/articles", {
    title,
    category_id: category.id,
    body: "Body",
  });
  await admin.dispose();
}

test("the header dropdown and search narrow the article list", async ({
  page,
}) => {
  const stamp = Date.now();
  const calm = `Calm ${stamp}`;
  const focus = `Focus ${stamp}`;
  await createArticle(`Breathe ${stamp}`, calm);
  await createArticle(`Concentrate ${stamp}`, focus);

  await page.goto("/articles/");
  const list = page.getByRole("main");
  await expect(list.getByText(`Breathe ${stamp}`)).toBeVisible();
  await expect(list.getByText(`Concentrate ${stamp}`)).toBeVisible();

  const dropdown = page
    .getByRole("combobox", { name: "Article category" })
    .first();
  await dropdown.click();
  await page.getByRole("option", { name: focus }).click();
  await expect(list.getByText(`Concentrate ${stamp}`)).toBeVisible();
  await expect(list.getByText(`Breathe ${stamp}`)).toHaveCount(0);

  // The category is in the address, so a reload keeps it.
  await expect(page).toHaveURL(/\?category=\d+/);
  await page.reload();
  await expect(list.getByText(`Concentrate ${stamp}`)).toBeVisible();
  await expect(list.getByText(`Breathe ${stamp}`)).toHaveCount(0);

  await dropdown.click();
  await page.getByRole("option", { name: "All", exact: true }).click();
  const search = page.getByRole("search").getByRole("searchbox").first();
  await expect(search).toHaveAttribute("maxlength", "200");
  await search.fill(`Breathe ${stamp}`);
  await search.press("Enter");
  await expect(page).toHaveURL(/\/articles\/\?q=Breathe/);
  await expect(list.getByText(`Breathe ${stamp}`)).toBeVisible();
  await expect(list.getByText(`Concentrate ${stamp}`)).toHaveCount(0);

  await list.getByText(`Breathe ${stamp}`).click();
  await expect(page).toHaveURL(/\/articles\/\d+\/$/);
  await expect(page.getByRole("search")).toHaveCount(0);
});

test("the categories load once for the header and the list", async ({
  page,
}) => {
  let requests = 0;
  await page.route("**/api/articles/categories", async (route) => {
    requests += 1;
    await route.continue();
  });
  await page.goto("/articles/");
  await expect(page.getByRole("main")).toBeVisible();
  await page.waitForLoadState("networkidle");
  expect(requests).toBe(1);
});

test("a failed category load shows the list error and Retry recovers", async ({
  page,
}) => {
  let failing = true;
  await page.route("**/api/articles/categories", async (route) => {
    if (failing) await route.abort();
    else await route.continue();
  });
  await page.goto("/articles/");
  await expect(page.getByRole("alert")).toBeVisible();

  failing = false;
  await page.getByRole("button", { name: "Retry" }).click();
  await expect(page.getByRole("alert")).toHaveCount(0);
});
