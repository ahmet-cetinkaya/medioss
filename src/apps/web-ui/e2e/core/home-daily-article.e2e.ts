// Home's "Today's suggestion" stacks today's article below the meditation,
// the continue card grows to the same height beside it, and on a phone the
// two cards stack in one column without sideways scrolling.
import type { Page } from "@playwright/test";
import { getJson, newApi, postJson } from "../support/api-client";
import { storageStatePath } from "../support/auth";
import { expect, test } from "../support/test-fixture";

type Id = { id: number };
type DailyArticle = {
  id: number;
  title: string;
  description: string;
  excerpt: string;
};

const PHONE = { width: 360, height: 740 };
const DESKTOP = { width: 1280, height: 900 };

test.use({ storageState: storageStatePath("member") });

/** Makes sure at least one article exists, then returns today's pick. */
async function todaysArticle(): Promise<DailyArticle> {
  const admin = await newApi(storageStatePath("admin"));
  const category = await postJson<Id>(admin, "/api/articles/categories", {
    name: `Daily ${Date.now()}`,
  });
  await postJson(admin, "/api/articles/articles", {
    title: `Daily read ${Date.now()}`,
    category_id: category.id,
    body: "Body",
  });
  await admin.dispose();
  const member = await newApi(storageStatePath("member"));
  const pick = await getJson<DailyArticle>(
    member,
    "/api/articles/daily-article",
  );
  await member.dispose();
  return pick;
}

const panel = (page: Page, heading: string) =>
  page.locator("section[data-slot='panel']", {
    has: page.getByRole("heading", { level: 2, name: heading, exact: true }),
  });

test("today's article sits below the meditation pick and opens the article", async ({
  page,
}) => {
  const pick = await todaysArticle();
  await page.setViewportSize(DESKTOP);
  await page.goto("/");

  const suggestion = page.getByRole("region", { name: "Today's suggestion" });
  const meditation = suggestion.getByRole("region", { name: "Meditation" });
  const article = suggestion.getByRole("region", { name: "Article" });
  await expect(meditation.getByRole("link", { name: /^Play / })).toBeVisible();
  const link = article.getByRole("link", { name: pick.title });
  await expect(link).toBeVisible();
  // The pill shows the start of the body under the title; its accessible
  // description carries the category chip with its "Category" prefix.
  await expect(link).toHaveAccessibleDescription(/Category/);
  await expect(link.getByText(pick.description || pick.excerpt)).toBeVisible();
  // The category shows as a chip under the description.
  await expect(link).toContainText("Category");

  const meditationBox = await meditation.boundingBox();
  const articleBox = await article.boundingBox();
  expect(articleBox!.y).toBeGreaterThanOrEqual(
    meditationBox!.y + meditationBox!.height,
  );

  await link.click();
  await page.waitForURL((url) => url.pathname === `/articles/${pick.id}/`);
});

test("the continue card is as tall as the suggestion card beside it", async ({
  page,
}) => {
  await todaysArticle();
  await page.setViewportSize(DESKTOP);
  await page.goto("/");
  const suggestion = panel(page, "Today's suggestion");
  const resume = panel(page, "Continue");
  await expect(
    suggestion.getByRole("region", { name: "Article" }).getByRole("link"),
  ).toBeVisible();

  const left = await resume.boundingBox();
  const right = await suggestion.boundingBox();
  expect(Math.abs(left!.y - right!.y)).toBeLessThanOrEqual(1);
  expect(Math.abs(left!.height - right!.height)).toBeLessThanOrEqual(1);
});

test("on a 360 px phone the cards stack and the page does not scroll sideways", async ({
  page,
}) => {
  await todaysArticle();
  await page.setViewportSize(PHONE);
  await page.goto("/");
  const suggestion = panel(page, "Today's suggestion");
  const resume = panel(page, "Continue");
  await expect(
    suggestion.getByRole("region", { name: "Article" }).getByRole("link"),
  ).toBeVisible();

  const top = await resume.boundingBox();
  const below = await suggestion.boundingBox();
  expect(below!.y).toBeGreaterThanOrEqual(top!.y + top!.height);
  expect(below!.x + below!.width).toBeLessThanOrEqual(PHONE.width);
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - window.innerWidth,
  );
  expect(overflow).toBeLessThanOrEqual(0);
});
