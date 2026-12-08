// The article reading page and the Articles list: the article title is the
// page's only h1, a table has cell padding and a header row, a long article
// scrolls by keyboard, the list excerpt skips table syntax, and a phone has a
// way back.
import AxeBuilder from "@axe-core/playwright";
import type { Page } from "@playwright/test";
import { newApi, postJson } from "../support/api-client";
import { storageStatePath } from "../support/auth";
import { expect, test } from "../support/test-fixture";

type Id = { id: number };
type Seeded = { id: number; title: string };

const PHONE = { width: 360, height: 740 };
const DESKTOP = { width: 1280, height: 720 };
const LONG_PARAGRAPH_COUNT = 40;
const FOCUS_RING_WIDTH = "2px";
const MIN_TEXT_SIZE_PX = 11;

test.use({ storageState: storageStatePath("member") });

/** A long article that opens with a sentence and a table, like a real one. */
async function seedLongArticleWithTable(): Promise<Seeded> {
  const stamp = Date.now();
  const title = `A five-minute practice ${stamp}`;
  const filler = Array.from(
    { length: LONG_PARAGRAPH_COUNT },
    (_, index) =>
      `Paragraph ${index + 1}: breathe in slowly, hold, and let the breath go.`,
  ).join("\n\n");
  const body = `Start small.\n\n| Day | Minutes |\n|---|---|\n| Mon | 5 |\n| Wed | 7 |\n\n${filler}`;
  const admin = await newApi(storageStatePath("admin"));
  const category = await postJson<Id>(admin, "/api/articles/categories", {
    name: `Reading ${stamp}`,
  });
  const article = await postJson<Id>(admin, "/api/articles/articles", {
    title,
    category_id: category.id,
    body,
  });
  await admin.dispose();
  return { id: article.id, title };
}

const hasHorizontalScroll = (page: Page) =>
  page.evaluate(
    () =>
      document.documentElement.scrollWidth >
      document.documentElement.clientWidth,
  );

test.describe("article reading", () => {
  let article: Seeded;

  test.beforeAll(async () => {
    article = await seedLongArticleWithTable();
  });

  test("the article title is the h1 and the document title", async ({
    page,
  }) => {
    await page.goto(`/articles/${article.id}/`);

    await expect(
      page.getByRole("heading", { level: 1, name: article.title }),
    ).toBeVisible();
    await expect(page.getByRole("heading", { level: 1 })).toHaveCount(1);
    await expect(page).toHaveTitle(`${article.title} · MediOSS`);
  });

  test("the title sits in the same column as the text", async ({ page }) => {
    await page.setViewportSize(DESKTOP);
    await page.goto(`/articles/${article.id}/`);

    const heading = page.getByRole("heading", { level: 1 });
    const firstParagraph = page.locator(".article-body p").first();
    await expect(firstParagraph).toBeVisible();
    const headingBox = await heading.boundingBox();
    const paragraphBox = await firstParagraph.boundingBox();
    expect(Math.round(headingBox!.x)).toBe(Math.round(paragraphBox!.x));
  });

  test("a table has padded cells and a bold header row", async ({ page }) => {
    await page.goto(`/articles/${article.id}/`);

    const header = page.locator(".article-body th").first();
    const cell = page.locator(".article-body td").first();
    const headerWeight = await header.evaluate(
      (element) => getComputedStyle(element).fontWeight,
    );
    const cellPadding = await cell.evaluate(
      (element) => getComputedStyle(element).paddingLeft,
    );
    expect(Number(headerWeight)).toBeGreaterThanOrEqual(600);
    expect(parseFloat(cellPadding)).toBeGreaterThan(0);
  });

  test("a table fits a phone without sideways scrolling", async ({ page }) => {
    await page.setViewportSize(PHONE);
    await page.goto(`/articles/${article.id}/`);

    await expect(page.locator(".article-body table")).toBeVisible();
    expect(await hasHorizontalScroll(page)).toBe(false);
  });

  test("the long article is keyboard scrollable, with a 2 px focus ring", async ({
    page,
  }) => {
    await page.setViewportSize(DESKTOP);
    await page.goto(`/articles/${article.id}/`);
    await expect(page.locator(".article-body table")).toBeVisible();

    const scan = await new AxeBuilder({ page })
      .withRules(["scrollable-region-focusable"])
      .analyze();
    expect(scan.violations).toEqual([]);

    const articlePanel = page.getByRole("article", { name: article.title });
    await articlePanel.focus();
    await page.keyboard.press("Tab");
    await page.keyboard.press("Shift+Tab");
    await expect(articlePanel).toBeFocused();
    const outlineWidth = await articlePanel.evaluate(
      (element) => getComputedStyle(element).outlineWidth,
    );
    expect(outlineWidth).toBe(FOCUS_RING_WIDTH);

    const scroller = page.locator("main").locator("xpath=..");
    const before = await scroller.evaluate((element) => element.scrollTop);
    await page.keyboard.press("PageDown");
    await expect
      .poll(() => scroller.evaluate((element) => element.scrollTop))
      .toBeGreaterThan(before);
  });

  test("a phone has a Back to Articles control that returns to the list", async ({
    page,
  }) => {
    await page.setViewportSize(PHONE);
    await page.goto(`/articles/${article.id}/`);

    await page.getByRole("button", { name: "Back to Articles" }).click();
    await expect(page).toHaveURL(/\/articles\/$/);
    await expect(
      page.getByRole("heading", { level: 1, name: "Articles" }),
    ).toBeVisible();
  });
});

test.describe("articles list", () => {
  let article: Seeded;

  test.beforeAll(async () => {
    article = await seedLongArticleWithTable();
  });

  test("the card excerpt skips table syntax and does not rename the link", async ({
    page,
  }) => {
    await page.goto("/articles/");

    const card = page.getByRole("link", { name: article.title, exact: true });
    await expect(card).toBeVisible();
    const excerpt = card.locator("span.line-clamp-3");
    await expect(excerpt).toContainText("Start small.");
    await expect(excerpt).not.toContainText("|");
    await expect(card).toHaveAccessibleDescription(/Start small\./);
  });

  test("the phone search and filter row is inside a landmark", async ({
    page,
  }) => {
    await page.setViewportSize(PHONE);
    await page.goto("/articles/");
    await expect(page.getByRole("search")).toBeVisible();

    const scan = await new AxeBuilder({ page }).withRules(["region"]).analyze();
    expect(scan.violations).toEqual([]);
  });

  test("the bottom bar labels are at least 11 px and never split a word", async ({
    page,
  }) => {
    await page.setViewportSize(PHONE);
    await page.goto("/articles/");

    const bottomBar = page.getByRole("navigation", {
      name: "Bottom navigation",
    });
    await expect(bottomBar.getByRole("link").first()).toBeVisible();
    const labels = bottomBar.locator("a > span, button > span");
    const measures = await labels.evaluateAll((spans) =>
      spans.map((span) => {
        const range = document.createRange();
        range.selectNodeContents(span);
        const lines = new Set(
          Array.from(range.getClientRects()).map((rect) =>
            Math.round(rect.top),
          ),
        );
        const words = (span.textContent ?? "").split(" ");
        return {
          text: span.textContent,
          fontSize: parseFloat(getComputedStyle(span).fontSize),
          lineCount: lines.size,
          wordCount: words.length,
        };
      }),
    );
    expect(measures.length).toBeGreaterThan(0);
    for (const measure of measures) {
      expect(measure.fontSize, measure.text ?? "").toBeGreaterThanOrEqual(
        MIN_TEXT_SIZE_PX,
      );
      // One line per word at most: a word never breaks across lines.
      expect(measure.lineCount, measure.text ?? "").toBeLessThanOrEqual(
        measure.wordCount,
      );
    }
  });
});
