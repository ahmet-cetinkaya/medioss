// On a phone the practice heatmap scrolls; no month name above it may show
// cut under the weekday column, wherever the heatmap is scrolled.
import type { Page } from "@playwright/test";
import { storageStatePath } from "../support/auth";
import { expect, test } from "../support/test-fixture";

const PHONE = { width: 390, height: 844 };

test.use({ storageState: storageStatePath("member") });

/** Visible month names whose left edge is under the weekday column cover. */
async function cutMonthNames(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const cover = document.querySelector("[data-month-cover]");
    if (!cover) return ["no cover"];
    const coverRight = cover.getBoundingClientRect().right;
    return [...document.querySelectorAll<HTMLElement>("[data-month-name]")]
      .filter((name) => getComputedStyle(name).visibility !== "hidden")
      .filter((name) => name.getBoundingClientRect().left < coverRight)
      .map((name) => name.textContent?.trim() ?? "");
  });
}

test("heatmap month names are never cut on a phone", async ({ page }) => {
  await page.setViewportSize(PHONE);
  await page.goto("/stats/");
  const heatmap = page.getByRole("region", { name: /Practice calendar/ });
  await expect(heatmap).toBeVisible();
  await expect(page.locator("[data-month-name]").first()).toBeAttached();

  for (const offset of [Number.MAX_SAFE_INTEGER, 37, 0]) {
    await heatmap.evaluate((node, left) => (node.scrollLeft = left), offset);
    await expect.poll(() => cutMonthNames(page)).toEqual([]);
  }
});

test("heatmap month names are never cut after the window is resized", async ({
  page,
}) => {
  await page.setViewportSize(PHONE);
  await page.goto("/stats/");
  const heatmap = page.getByRole("region", { name: /Practice calendar/ });
  await expect(heatmap).toBeVisible();
  await expect(page.locator("[data-month-name]").first()).toBeAttached();
  await heatmap.evaluate((node) => (node.scrollLeft = 37));

  for (const width of [PHONE.width + 90, PHONE.width - 40, PHONE.width]) {
    await page.setViewportSize({ width, height: PHONE.height });
    await expect.poll(() => cutMonthNames(page)).toEqual([]);
  }
});
