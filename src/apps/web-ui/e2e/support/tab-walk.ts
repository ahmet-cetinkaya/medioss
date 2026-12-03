import type { Page } from "@playwright/test";
import { expect } from "./test-fixture";

const MAX_TAB_STOPS = 400;

/** Selector of controls a keyboard user must be able to reach. Radios are left
 *  out: a radio group is one Tab stop and its members move with the arrow keys. */
const TABBABLE =
  'a[href], button:not([disabled]), input:not([disabled]):not([type="hidden"]):not([type="radio"]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

/** On the page already open, Tab must reach every visible control and never trap focus. */
export async function expectEveryControlReachedByTab(
  page: Page,
  label: string,
): Promise<void> {
  await page.waitForLoadState("networkidle");
  const expected = await page.evaluate((selector) => {
    const nameOf = (element: Element) =>
      `${element.tagName}:${element.getAttribute("aria-label") ?? element.textContent?.trim().slice(0, 30) ?? ""}`;
    return [...document.querySelectorAll(selector)]
      .filter((element) => {
        const box = element.getBoundingClientRect();
        const style = getComputedStyle(element);
        return box.width > 0 && box.height > 0 && style.visibility !== "hidden";
      })
      .map(nameOf);
  }, TABBABLE);
  const reached = new Set<string>();
  let leftPage = false;
  for (let stop = 0; stop < MAX_TAB_STOPS; stop++) {
    await page.keyboard.press("Tab");
    const name = await page.evaluate(() => {
      const active = document.activeElement;
      if (!active || active === document.body) return null;
      return `${active.tagName}:${active.getAttribute("aria-label") ?? active.textContent?.trim().slice(0, 30) ?? ""}`;
    });
    if (name === null) {
      leftPage = true;
      break;
    }
    reached.add(name);
  }
  const unreachable = expected.filter((name) => !reached.has(name));
  expect(unreachable, `${label} controls never focused by Tab`).toEqual([]);
  expect(
    leftPage || reached.size >= expected.length,
    `${label} focus order`,
  ).toBe(true);
}
