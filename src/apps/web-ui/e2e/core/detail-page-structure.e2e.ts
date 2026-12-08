// Program and Player structure and focus: the item name is the page's h1 and
// the document title, the desktop reading order matches the focus order, the
// focus ring is fully opaque the moment a control takes focus, and the
// sidebar fits a laptop-height window.
import type { Locator, Page } from "@playwright/test";
import { storageStatePath } from "../support/auth";
import { readSeed } from "../support/seed-content";
import { expect, test } from "../support/test-fixture";

const DESKTOP = { width: 1280, height: 800 };
const MIN_TEXT_SIZE_PX = 11;

test.use({ storageState: storageStatePath("member") });

const TRANSITION_SETTLE_MS = 500;

/**
 * The outline color read in the same task that focuses the control, so a ring
 * that fades in (a color transition) is caught at its first frame. The control
 * has had keyboard focus before, so the browser shows the keyboard ring.
 */
async function ringColorAtFocus(
  page: Page,
  control: Locator,
): Promise<{ ring: string; expected: string }> {
  await control.focus();
  await page.keyboard.press("Tab");
  await page.keyboard.press("Shift+Tab");
  await control.evaluate((element) => (element as HTMLElement).blur());
  await page.waitForTimeout(TRANSITION_SETTLE_MS);
  return control.evaluate((element) => {
    (element as HTMLElement).focus();
    const ring = getComputedStyle(element).outlineColor;
    const probe = document.createElement("div");
    probe.style.outlineColor = "var(--accent-strong)";
    document.body.append(probe);
    const expected = getComputedStyle(probe).outlineColor;
    probe.remove();
    return { ring, expected };
  });
}

test.describe("program page", () => {
  test("the program title is the h1 and the document title", async ({
    page,
  }) => {
    const { withCover } = readSeed().programs;
    await page.goto(`/program/?id=${withCover.id}`);

    await expect(
      page.getByRole("heading", { level: 1, name: withCover.title }),
    ).toBeVisible();
    await expect(page.getByRole("heading", { level: 1 })).toHaveCount(1);
    await expect(page).toHaveTitle(`${withCover.title} · MediOSS`);
  });

  test("on a desktop the hero comes before the sessions, as in the focus order", async ({
    page,
  }) => {
    const { withCover } = readSeed().programs;
    await page.setViewportSize(DESKTOP);
    await page.goto(`/program/?id=${withCover.id}`);

    const start = page.getByRole("link", {
      name: /^(Start|Continue|Play again)$/,
    });
    const firstSession = page
      .getByRole("region", { name: "Sessions" })
      .getByRole("link")
      .first();
    const startBox = await start.boundingBox();
    const sessionBox = await firstSession.boundingBox();
    expect(startBox!.x).toBeLessThan(sessionBox!.x);
  });

  test("a phone has a Back to Library link", async ({ page }) => {
    const { withCover } = readSeed().programs;
    await page.setViewportSize({ width: 360, height: 740 });
    await page.goto(`/program/?id=${withCover.id}`);

    await page.getByRole("link", { name: "Back to Library" }).click();
    await expect(page).toHaveURL(/\/library\/$/);
  });
});

test.describe("player page", () => {
  test("the meditation name is the first heading and no 'Now playing' heading precedes it", async ({
    page,
  }) => {
    const { meditationId } = readSeed().meditationNotes[0];
    await page.goto(`/player/?id=${meditationId}`);

    const headings = page.getByRole("heading");
    await expect(headings.first()).toHaveJSProperty("tagName", "H1");
    await expect(
      page.getByRole("heading", { name: "Now playing" }),
    ).toHaveCount(0);
  });

  test("the skip hint text is at least 11 px", async ({ page }) => {
    const { meditationId } = readSeed().meditationNotes[0];
    await page.goto(`/player/?id=${meditationId}`);

    const hint = page
      .getByRole("button", { name: /^Back 10 seconds$/ })
      .locator("xpath=..")
      .locator("span[aria-hidden='true']")
      .last();
    const size = await hint.evaluate((element) =>
      parseFloat(getComputedStyle(element).fontSize),
    );
    expect(size).toBeGreaterThanOrEqual(MIN_TEXT_SIZE_PX);
  });

  test("the transport buttons show a solid focus ring on keyboard focus", async ({
    page,
  }) => {
    const { meditationId } = readSeed().meditationNotes[0];
    await page.goto(`/player/?id=${meditationId}`);

    const play = page.getByRole("button", { name: "Play", exact: true });
    const { ring, expected } = await ringColorAtFocus(page, play);
    expect(ring).toBe(expected);
  });
});

test.describe("app shell", () => {
  test("a sidebar link shows a solid focus ring the moment it is focused", async ({
    page,
  }) => {
    await page.setViewportSize(DESKTOP);
    await page.goto("/library/");
    const sidebar = page.getByRole("navigation", { name: "Main navigation" });

    const focused = sidebar.getByRole("link", { name: "Home" });
    const { ring, expected } = await ringColorAtFocus(page, focused);
    expect(ring).toBe(expected);
  });

  test("the whole sidebar fits an 800 px tall window", async ({ page }) => {
    await page.setViewportSize(DESKTOP);
    await page.goto("/library/");

    const sidebar = page.getByRole("navigation", { name: "Main navigation" });
    const fits = await sidebar.evaluate(
      (nav) => nav.scrollHeight <= nav.clientHeight,
    );
    expect(fits).toBe(true);
  });
});
