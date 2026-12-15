// The Articles list: the category dropdown and the search sit in the shell
// header, like the Library's, and narrow the list.
import { newApi, postJson } from "../support/api-client";
import { storageStatePath } from "../support/auth";
import { expect, test } from "../support/test-fixture";
import { PREVIEW_LIMIT } from "../../src/lib/screens/articles/articles-groups";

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

// Tailwind max-w-3xl: the width of the Settings sections and the article card.
const MAX_READABLE_WIDTH = 768;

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
    .getByRole("combobox", { name: "Filter articles" })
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

test("the list is grouped by category and never scrolls sideways", async ({
  page,
}) => {
  const stamp = Date.now();
  const admin = await newApi(storageStatePath("admin"));
  const sleep = await postJson<Id>(admin, "/api/articles/categories", {
    name: `Sleep ${stamp}`,
  });
  const focus = await postJson<Id>(admin, "/api/articles/categories", {
    name: `Focus ${stamp}`,
  });
  // Many articles in one category and a long name, to stress the width.
  const titles = Array.from(
    { length: 7 },
    (_, index) => `Sleep article ${index} ${"long ".repeat(8)}${stamp}`,
  );
  for (const title of titles) {
    await postJson(admin, "/api/articles/articles", {
      title,
      category_id: sleep.id,
      body: "Body",
    });
  }
  await postJson(admin, "/api/articles/articles", {
    title: `Focus article ${stamp}`,
    category_id: focus.id,
    body: "Body",
  });
  await admin.dispose();

  for (const viewport of [
    { width: 1280, height: 800 },
    { width: 390, height: 844 },
  ]) {
    await page.setViewportSize(viewport);
    await page.goto("/articles/");
    const sleepGroup = page.getByRole("region", { name: `Sleep ${stamp}` });
    const focusGroup = page.getByRole("region", { name: `Focus ${stamp}` });
    await expect(
      sleepGroup.getByRole("heading", { name: `Sleep ${stamp}` }),
    ).toBeVisible();
    // The overview shows a long category's newest few; "Show all" lists the
    // rest (category-show-all.e2e.ts).
    await expect(sleepGroup.getByRole("listitem")).toHaveCount(PREVIEW_LIMIT);
    await expect(focusGroup.getByRole("listitem")).toHaveCount(1);

    // Every group wraps its cards: nothing scrolls sideways, and the page
    // itself does not either.
    const scrollsSideways = await page.evaluate(() => {
      const wide = (element: Element) =>
        element.scrollWidth > element.clientWidth;
      return (
        wide(document.documentElement) ||
        [...document.querySelectorAll("main section ul")].some(wide)
      );
    });
    expect(scrollsSideways).toBe(false);
  }
});

test("a card shows a short excerpt, and the article page is full width without a Back button", async ({
  page,
}) => {
  const stamp = Date.now();
  const admin = await newApi(storageStatePath("admin"));
  const category = await postJson<Id>(admin, "/api/articles/categories", {
    name: `Excerpt ${stamp}`,
  });
  const title = `Excerpt article ${stamp}`;
  await postJson(admin, "/api/articles/articles", {
    title,
    category_id: category.id,
    body: `# Heading\n\nSome **bold** words about calm, with [a link](https://example.test).\n\n${"More text. ".repeat(60)}`,
  });
  await admin.dispose();

  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/articles/");
  const group = page.getByRole("region", { name: `Excerpt ${stamp}` });
  const card = group.getByRole("link", { name: new RegExp(title) });
  await expect(card).toContainText(
    "Heading Some bold words about calm, with a link",
  );
  // Plain text only, and cut short.
  const text = (await card.innerText()).replace(title, "");
  expect(text).not.toMatch(/[*#\[\]]/);
  expect(text.length).toBeLessThan(200);
  const box = await card.boundingBox();
  expect(box?.width).toBeLessThan(300);

  await card.click();
  await expect(page).toHaveURL(/\/articles\/\d+\/$/);
  const panel = page.getByRole("article");
  await expect(panel).toBeVisible();
  await expect(
    page.getByRole("button", { name: "Back to Articles" }),
  ).toHaveCount(0);
  const panelBox = await panel.boundingBox();
  expect(panelBox!.width).toBeLessThanOrEqual(MAX_READABLE_WIDTH);
});

test("the article text stays in a centered, readable column on a large screen", async ({
  page,
}) => {
  const stamp = Date.now();
  const admin = await newApi(storageStatePath("admin"));
  const category = await postJson<Id>(admin, "/api/articles/categories", {
    name: `Wide ${stamp}`,
  });
  await postJson(admin, "/api/articles/articles", {
    title: `Wide article ${stamp}`,
    category_id: category.id,
    body: "A long line of text. ".repeat(200),
  });
  await admin.dispose();

  await page.setViewportSize({ width: 2400, height: 1200 });
  await page.goto("/articles/");
  await page
    .getByRole("link", { name: new RegExp(`Wide article ${stamp}`) })
    .click();
  const panelBox = await page.getByRole("article").boundingBox();
  const mainBox = await page.getByRole("main").boundingBox();
  const bodyBox = await page.locator(".article-body").boundingBox();
  // The panel itself is the narrow, centered card (like Settings), and the
  // text fills it.
  expect(panelBox!.width).toBeLessThanOrEqual(MAX_READABLE_WIDTH);
  const left = panelBox!.x - mainBox!.x;
  const right = mainBox!.x + mainBox!.width - (panelBox!.x + panelBox!.width);
  expect(Math.abs(left - right)).toBeLessThan(2);
  expect(bodyBox!.x).toBeGreaterThanOrEqual(panelBox!.x);
  expect(bodyBox!.x + bodyBox!.width).toBeLessThanOrEqual(
    panelBox!.x + panelBox!.width,
  );
});
