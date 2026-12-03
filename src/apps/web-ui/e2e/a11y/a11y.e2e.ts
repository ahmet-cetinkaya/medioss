// Spec 0011: this is the merge-gating accessibility scan (the `a11y` Playwright
// project, run by the CI job of the same name). Origin: T25 of spec 0009.
// T25: axe-core (WCAG 2.0 A/AA + 2.1 AA) on every screen, the forced
// change-password view, and every dialog/sheet, in English and Turkish
// (SC-012). Zero serious or critical violations. Dialogs are only opened and
// cancelled, so no shared data changes. JSON evidence goes to
// .agents/evidence/ui-ux-design/T25/a11y/.
import fs from "node:fs";
import path from "node:path";
import type { Locator, Page } from "@playwright/test";
import { newApi, postJson } from "../support/api-client";
import { FIXTURES } from "../support/fixtures-media";
import { scanA11y } from "../support/a11y";
import { loginApi, storageStatePath, USERS } from "../support/auth";
import { evidenceDir } from "../support/evidence";
import { localeOptions, type AppLocale } from "../support/locale";
import { readSeed, SEED } from "../support/seed-content";
import { expectEveryControlReachedByTab } from "../support/tab-walk";
import { expect, test } from "../support/test-fixture";
import { viewport } from "../support/viewport";
import {
  deleteAccountMessages,
  profileMessages,
} from "../../src/lib/screens/settings/settings.messages";
import {
  soundAdminMessages,
  userMessages,
} from "../../src/lib/screens/admin/admin.messages";
import { playerMessages } from "../../src/lib/screens/player/player.messages";
import { soundscapeMessages } from "../../src/lib/screens/soundscape/soundscape.messages";
import {
  actionMessages,
  navMessages,
} from "../../src/lib/i18n/common.messages";
import { signOutMessages } from "../../src/lib/components/shell/shell.messages";
import { seedArticle, type SeededArticle } from "../support/seed-article";
import { articlesAdminMessages } from "../../src/lib/screens/articles/articles.messages";

type Copy = Record<AppLocale, string | ((p: any) => string)>;

/** Resolves a co-located message for `locale`, filling `{param}` placeholders. */
function copy(
  message: Copy,
  locale: AppLocale,
  params: Record<string, string | number> = {},
): string {
  const entry = message[locale];
  if (typeof entry === "function") return entry(params);
  return entry.replace(/\{(\w+)\}/g, (_, key) => String(params[key]));
}

const dialogs = (page: Page): Locator =>
  page.locator('[role="dialog"], [role="alertdialog"]');

/** Waits for the screen's data to load and for animations to finish. */
async function chooseMenuAction(
  page: Page,
  menu: string | RegExp,
  action: string,
): Promise<void> {
  await page.getByRole("button", { name: menu }).first().click();
  await page.getByRole("menuitem", { name: action, exact: true }).click();
}

async function settle(page: Page): Promise<void> {
  await page.waitForLoadState("networkidle");
  await expect(page.locator('[data-region-state="loading"]')).toHaveCount(0);
  await page.evaluate(() =>
    Promise.all(
      document
        .getAnimations()
        .filter(
          (animation) =>
            animation.effect?.getComputedTiming().iterations !== Infinity,
        )
        .map((animation) => animation.finished.catch(() => undefined)),
    ),
  );
}

async function scan(page: Page, name: string): Promise<void> {
  await settle(page);
  const violations = await scanA11y(page, { task: "T25", name });
  // scanA11y writes into T25/; keep the per-scan evidence under T25/a11y/.
  const dir = evidenceDir("T25");
  const target = path.join(dir, "a11y");
  fs.mkdirSync(target, { recursive: true });
  const file = `axe-${name.replace(/[^a-zA-Z0-9._-]+/g, "-")}.json`;
  fs.renameSync(path.join(dir, file), path.join(target, file));
  expect(violations, JSON.stringify(violations, null, 2)).toEqual([]);
}

async function scanDialog(page: Page, name: string): Promise<void> {
  await expect(dialogs(page)).toHaveCount(1);
  await scan(page, name);
  await page.keyboard.press("Escape");
  await expect(dialogs(page)).toHaveCount(0);
}

/** A new member with a permanent password, so avatar/delete never touch shared users. */
async function createFreshUser(
  tag: string,
): Promise<{ email: string; password: string }> {
  const email = `t25-${tag}-${Date.now()}@example.test`;
  const temporary = "t25-e2e-temp-1";
  const password = "t25-e2e-pass-1";
  const admin = await newApi(storageStatePath("admin"));
  await postJson(admin, "/api/identity/users", { email, password: temporary });
  await admin.dispose();
  const first = await loginApi(email, temporary);
  await postJson(first, "/api/identity/me/password", { password });
  await first.dispose();
  return { email, password };
}

for (const locale of ["en", "tr"] as const) {
  test.describe(`a11y (${locale})`, () => {
    test.use(localeOptions(locale));

    test.describe("member screens", () => {
      test.use({ storageState: storageStatePath("member") });

      test("screens, flagged view and dialogs have no serious or critical violations", async ({
        page,
      }) => {
        test.setTimeout(240_000);
        const seed = readSeed();
        const memberScreens: [string, string][] = [
          ["home", "/"],
          ["library", "/library/"],
          ["program", `/program/?id=${seed.programs.withCover.id}`],
          ["player", `/player/?id=${seed.meditationNotes[0].meditationId}`],
          ["soundscape", "/soundscape/"],
          ["mood", "/mood/"],
          ["history", "/history/"],
          ["stats", "/stats/"],
          ["settings", "/settings/"],
          ["about", "/about/"],
        ];
        for (const [name, url] of memberScreens) {
          await page.goto(url);
          await scan(page, `${locale}-screen-${name}`);
        }

        // Sign-out (shell).
        await page.goto("/stats/");
        await settle(page);
        await page
          .getByRole("navigation")
          .getByRole("button", { name: copy(navMessages.signOut, locale) })
          .first()
          .click();
        await expect(
          page.getByRole("alertdialog", {
            name: copy(signOutMessages.title, locale),
          }),
        ).toBeVisible();
        await scanDialog(page, `${locale}-dialog-sign-out`);

        // Note delete (player).
        await page.goto(`/player/?id=${seed.meditationNotes[0].meditationId}`);
        await settle(page);
        await page
          .getByRole("button", {
            name: copy(playerMessages.deleteNote, locale),
          })
          .first()
          .click();
        await scanDialog(page, `${locale}-dialog-note-delete`);

        // Mix rename + delete (soundscape).
        await page.goto("/soundscape/");
        await settle(page);
        const mix = { name: SEED.mixes.evening };
        await page
          .getByRole("button", {
            name: copy(soundscapeMessages.renameMix, locale, mix),
          })
          .click();
        await scanDialog(page, `${locale}-dialog-mix-rename`);
        await page
          .getByRole("button", {
            name: copy(soundscapeMessages.deleteMix, locale, mix),
          })
          .click();
        await scanDialog(page, `${locale}-dialog-mix-delete`);

        // Mood delete.
        await page.goto("/mood/");
        await settle(page);
        await chooseMenuAction(
          page,
          locale === "en" ? /^Actions for entry/ : /kaydı için işlemler$/,
          copy(actionMessages.delete, locale),
        );
        await scanDialog(page, `${locale}-dialog-mood-delete`);

        // Shell layouts: rail (768px) and bottom bar (375px).
        for (const width of [768, 375] as const) {
          await page.setViewportSize(viewport(width));
          await page.goto("/");
          await scan(page, `${locale}-screen-home-${width}`);
        }

        // More sheet (375px).
        await page.setViewportSize(viewport(375));
        await page.goto("/stats/");
        await settle(page);
        await page
          .getByRole("button", { name: copy(navMessages.more, locale) })
          .click();
        await scanDialog(page, `${locale}-sheet-more-375`);
      });

      test("the forced change-password view has no serious or critical violations", async ({
        page,
      }) => {
        await page.route("**/api/identity/me", async (route) => {
          if (route.request().method() !== "GET") return route.fallback();
          const response = await route.fetch();
          const body = (await response.json()) as Record<string, unknown>;
          await route.fulfill({
            response,
            json: { ...body, must_change_password: true },
          });
        });
        await page.goto("/");
        await expect(
          page.locator("main form input[type=password]").first(),
        ).toBeVisible();
        await scan(page, `${locale}-screen-change-password`);
      });
    });

    test.describe("error states", () => {
      test.use({ storageState: storageStatePath("member") });

      test("data screens whose requests fail have no serious or critical violations", async ({
        page,
      }) => {
        test.setTimeout(120_000);
        const keepWorking = new Set(["/api/identity/me", "/api/meta"]);
        await page.route(
          (url) =>
            url.pathname.startsWith("/api/") && !keepWorking.has(url.pathname),
          (route) =>
            route.request().method() === "GET"
              ? route.fulfill({ status: 500, json: { error: "simulated" } })
              : route.continue(),
        );
        for (const [name, url] of [
          ["home", "/"],
          ["library", "/library/"],
          ["soundscape", "/soundscape/"],
          ["mood", "/mood/"],
          ["history", "/history/"],
          ["stats", "/stats/"],
          ["articles", "/articles/"],
        ] as const) {
          await page.goto(url);
          await scan(page, `${locale}-error-${name}`);
          await expectEveryControlReachedByTab(page, `${locale} error ${name}`);
        }
      });
    });

    test.describe("login", () => {
      test.use({ storageState: { cookies: [], origins: [] } });

      test("login has no serious or critical violations", async ({ page }) => {
        await page.goto("/login/");
        await expect(page.locator("form input[type=password]")).toBeVisible();
        await scan(page, `${locale}-screen-login`);
      });
    });

    test.describe("admin", () => {
      test.use({ storageState: storageStatePath("admin") });

      test("admin screen and dialogs have no serious or critical violations", async ({
        page,
      }) => {
        test.setTimeout(180_000);
        const seed = readSeed();
        await page.goto("/admin/");
        await scan(page, `${locale}-screen-admin`);

        await page.goto("/admin/users/");
        await settle(page);
        const email = { email: USERS.member.email };
        await page
          .getByRole("button", {
            name: copy(userMessages.disableNamed, locale, email),
          })
          .click();
        await scanDialog(page, `${locale}-dialog-user-disable`);
        await page
          .getByRole("button", {
            name: copy(userMessages.deleteNamed, locale, email),
          })
          .click();
        await scanDialog(page, `${locale}-dialog-user-delete`);

        await page.goto("/admin/soundscape/");
        await settle(page);
        const category = { name: seed.soundCategories.studio.name };
        const categoryMenu = copy(
          soundAdminMessages.categoryActions,
          locale,
          category,
        );
        await chooseMenuAction(
          page,
          categoryMenu,
          copy(actionMessages.rename, locale),
        );
        await scanDialog(page, `${locale}-dialog-category-rename`);
        await chooseMenuAction(
          page,
          categoryMenu,
          copy(actionMessages.delete, locale),
        );
        await scanDialog(page, `${locale}-dialog-category-delete`);

        await page
          .getByRole("button", {
            name: copy(
              soundAdminMessages.selectCategory,
              locale,
              seed.soundCategories.weather,
            ),
          })
          .click();
        const sound = { name: seed.sounds.rain.name };
        const sounds = page.getByRole("list").filter({
          has: page.getByText(seed.sounds.wind.name, { exact: true }),
        });
        const soundMenu = copy(soundAdminMessages.soundActions, locale, sound);
        await sounds
          .getByRole("button", { name: soundMenu, exact: true })
          .click();
        await page
          .getByRole("menuitem", {
            name: copy(actionMessages.edit, locale),
            exact: true,
          })
          .click();
        await scanDialog(page, `${locale}-dialog-sound-edit`);
        await sounds
          .getByRole("button", { name: soundMenu, exact: true })
          .click();
        await page
          .getByRole("menuitem", {
            name: copy(actionMessages.delete, locale),
            exact: true,
          })
          .click();
        await scanDialog(page, `${locale}-dialog-sound-delete`);
      });
    });

    test.describe("settings dialogs (fresh user)", () => {
      test.use({ storageState: { cookies: [], origins: [] } });

      test("avatar remove and account delete dialogs have no serious or critical violations", async ({
        page,
        context,
      }) => {
        const user = await createFreshUser(`a11y-${locale}`);
        const api = await loginApi(user.email, user.password);
        await context.addCookies((await api.storageState()).cookies);
        await api.dispose();

        await page.goto("/settings/");
        await settle(page);
        await page
          .locator('input[type="file"][accept^="image/"]')
          .setInputFiles(FIXTURES.coverPng);
        const remove = page.getByRole("button", {
          name: copy(profileMessages.removePicture, locale),
        });
        await expect(remove).toBeVisible();
        await remove.click();
        await scanDialog(page, `${locale}-dialog-avatar-remove`);

        const danger = page.getByRole("region", {
          name: copy(deleteAccountMessages.heading, locale),
          exact: true,
        });
        await danger
          .getByRole("button", {
            name: copy(deleteAccountMessages.action, locale),
          })
          .click();
        await scanDialog(page, `${locale}-dialog-account-delete`);
      });
    });
  });
}

for (const locale of ["en", "tr"] as const) {
  test.describe(`a11y articles (${locale})`, () => {
    test.use(localeOptions(locale));
    let seeded: SeededArticle;
    test.beforeAll(async () => {
      seeded = await seedArticle();
    });

    test.describe("member", () => {
      test.use({ storageState: storageStatePath("member") });

      test("list and reading view have no serious or critical violations", async ({
        page,
      }) => {
        await page.goto("/articles/");
        await expect(page.getByText(seeded.title)).toBeVisible();
        await scan(page, `${locale}-screen-articles-list`);
        await page.goto(`/articles/${seeded.id}/`);
        await expect(
          page.getByRole("heading", { name: "Heading" }),
        ).toBeVisible();
        await scan(page, `${locale}-screen-article-reading`);
      });
    });

    test.describe("admin", () => {
      test.use({ storageState: storageStatePath("admin") });

      test("articles admin, editor and dialogs have no serious or critical violations", async ({
        page,
      }) => {
        test.setTimeout(180_000);
        const m = articlesAdminMessages;
        await page.goto("/admin/articles/");
        await page
          .getByRole("button", {
            name: copy(m.selectCategory, locale, { name: seeded.categoryName }),
          })
          .click();
        await expect(page.getByText(seeded.title)).toBeVisible();
        await scan(page, `${locale}-screen-admin-articles`);

        await page
          .getByRole("button", { name: copy(m.addCategory, locale) })
          .click();
        await scanDialog(page, `${locale}-dialog-article-category-add`);

        await page
          .getByRole("button", {
            name: copy(m.deleteArticle, locale),
          })
          .first()
          .click();
        await scanDialog(page, `${locale}-dialog-article-delete`);

        await page
          .getByRole("button", { name: copy(m.newArticle, locale) })
          .click();
        await expect(
          page.getByLabel(copy(m.titleLabel, locale), { exact: true }),
        ).toBeVisible();
        await scan(page, `${locale}-screen-article-editor-new`);

        await page.goto("/admin/articles/");
        await page
          .getByRole("button", {
            name: copy(m.selectCategory, locale, { name: seeded.categoryName }),
          })
          .click();
        await page
          .getByRole("button", {
            name: copy(m.editArticle, locale, { title: seeded.title }),
          })
          .click();
        await expect(
          page.getByLabel(copy(m.titleLabel, locale), { exact: true }),
        ).toBeVisible();
        await scan(page, `${locale}-screen-article-editor-edit`);
      });
    });
  });
}
