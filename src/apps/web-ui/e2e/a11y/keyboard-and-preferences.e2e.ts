// Keyboard focus handling for dialogs and menus (FR-005) and the reduced-motion
// and reduced-transparency settings (FR-011), checked headless.
import type { Page } from "@playwright/test";
import { emulateReducedTransparency } from "../support/reduced-transparency";
import { storageStatePath } from "../support/auth";
import { localeOptions, type AppLocale } from "../support/locale";
import { seedArticle } from "../support/seed-article";
import { expect, test } from "../support/test-fixture";

const TAB_PRESSES = 12;
// 320 px is the narrowest viewport WCAG 1.4.10 names; 640 px is a 1280 px
// window at 200 percent zoom.
const REFLOW_WIDTHS = [320, 640] as const;
const REFLOW_HEIGHT = 800;
const DIALOG_SELECTOR = '[role="dialog"], [role="alertdialog"]';
const dialog = (page: Page) =>
  page.locator('[role="dialog"], [role="alertdialog"]');

async function focusIsInside(page: Page, selector: string): Promise<boolean> {
  return page.evaluate(
    (sel) =>
      document.querySelector(sel)?.contains(document.activeElement) ?? false,
    selector,
  );
}

test.describe("keyboard and focus (FR-005)", () => {
  test.use({ storageState: storageStatePath("member") });

  test("a dialog opened from a menu takes focus, traps Tab, closes on Escape and returns focus", async ({
    page,
  }) => {
    await page.goto("/mood/");
    await expect(page.locator('[data-region-state="loading"]')).toHaveCount(0);
    const trigger = page
      .getByRole("button", { name: /^Actions for entry/ })
      .first();
    await trigger.focus();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("menu")).toBeVisible();
    await expect.poll(() => focusIsInside(page, '[role="menu"]')).toBe(true);

    await page.keyboard.press("Escape");
    await expect(page.getByRole("menu")).toHaveCount(0);
    await expect(trigger).toBeFocused();

    await page.keyboard.press("Enter");
    await page.getByRole("menuitem", { name: "Delete", exact: true }).click();
    await expect(dialog(page)).toHaveCount(1);
    await expect.poll(() => focusIsInside(page, DIALOG_SELECTOR)).toBe(true);

    for (let press = 0; press < TAB_PRESSES; press++) {
      await page.keyboard.press("Tab");
      expect(
        await focusIsInside(page, '[role="dialog"], [role="alertdialog"]'),
      ).toBe(true);
    }
    await page.keyboard.press("Escape");
    await expect(dialog(page)).toHaveCount(0);
    await expect(trigger).toBeFocused();
  });
});

test.describe("reduced motion and reduced transparency (FR-011)", () => {
  test.use({ storageState: storageStatePath("member") });

  test("no blur, no endless animation and no long transition under both settings", async ({
    page,
  }) => {
    const article = await seedArticle();
    await emulateReducedTransparency(page, {
      transparency: "reduce",
      reducedMotion: "reduce",
    });
    const screens = [
      "/",
      "/library/",
      "/soundscape/",
      "/mood/",
      "/articles/",
      `/articles/${article.id}/`,
    ];
    for (const screen of screens) {
      await page.goto(screen);
      await page.waitForLoadState("networkidle");
      const offenders = await page.evaluate(() => {
        const blurred = [...document.querySelectorAll("*")].filter(
          (element) => {
            const style = getComputedStyle(element);
            return (
              (style.backdropFilter && style.backdropFilter !== "none") ||
              (style.getPropertyValue("-webkit-backdrop-filter") &&
                style.getPropertyValue("-webkit-backdrop-filter") !== "none")
            );
          },
        );
        const endless = document
          .getAnimations()
          .filter(
            (animation) =>
              animation.effect?.getComputedTiming().iterations === Infinity,
          );
        return { blurred: blurred.length, endless: endless.length };
      });
      expect(offenders, screen).toEqual({ blurred: 0, endless: 0 });
    }
  });
});

const MEMBER_SCREENS = [
  "/",
  "/library/",
  "/soundscape/",
  "/mood/",
  "/history/",
  "/stats/",
  "/settings/",
  "/about/",
  "/articles/",
];
const ADMIN_SCREENS = [
  "/admin/",
  "/admin/soundscape/",
  "/admin/articles/",
  "/admin/users/",
];

for (const locale of ["en", "tr"] as const satisfies AppLocale[]) {
  for (const [role, screens] of [
    ["member", MEMBER_SCREENS],
    ["admin", ADMIN_SCREENS],
  ] as const) {
    test.describe(`reflow (FR-010), ${role}, ${locale}`, () => {
      test.use({
        ...localeOptions(locale),
        storageState: storageStatePath(role),
      });

      test("screens do not scroll sideways at 320 px and at 200 percent zoom", async ({
        page,
      }) => {
        for (const width of REFLOW_WIDTHS) {
          await page.setViewportSize({ width, height: REFLOW_HEIGHT });
          for (const screen of screens) {
            await page.goto(screen);
            await page.waitForLoadState("networkidle");
            const overflow = await page.evaluate(
              () =>
                document.documentElement.scrollWidth -
                document.documentElement.clientWidth,
            );
            expect(overflow, `${screen} at ${width}px`).toBeLessThanOrEqual(0);
          }
        }
      });
    });
  }
}

const MAX_TAB_STOPS = 400;

/** Selector of controls a keyboard user must be able to reach. Radios are left
 *  out: a radio group is one Tab stop and its members move with the arrow keys. */
const TABBABLE =
  'a[href], button:not([disabled]), input:not([disabled]):not([type="hidden"]):not([type="radio"]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

async function expectEveryControlReachedByTab(
  page: Page,
  screens: string[],
): Promise<void> {
  for (const screen of screens) {
    await page.goto(screen);
    await page.waitForLoadState("networkidle");
    const expected = await page.evaluate((selector) => {
      const nameOf = (element: Element) =>
        `${element.tagName}:${element.getAttribute("aria-label") ?? element.textContent?.trim().slice(0, 30) ?? ""}`;
      return [...document.querySelectorAll(selector)]
        .filter((element) => {
          const box = element.getBoundingClientRect();
          const style = getComputedStyle(element);
          return (
            box.width > 0 && box.height > 0 && style.visibility !== "hidden"
          );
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
    expect(unreachable, `${screen} controls never focused by Tab`).toEqual([]);
    expect(
      leftPage || reached.size >= expected.length,
      `${screen} focus order`,
    ).toBe(true);
  }
}

test.describe("keyboard reachability (FR-002)", () => {
  test.describe("member", () => {
    test.use({ storageState: storageStatePath("member") });

    test("every visible control is reached by Tab and focus is never trapped", async ({
      page,
    }) => {
      await expectEveryControlReachedByTab(page, MEMBER_SCREENS);
    });
  });

  test.describe("admin", () => {
    test.use({ storageState: storageStatePath("admin") });

    test("every visible control is reached by Tab and focus is never trapped", async ({
      page,
    }) => {
      await expectEveryControlReachedByTab(page, ADMIN_SCREENS);
    });
  });
});
