// Spec 0017, programs: the Library and the admin program screens on more
// programs than one batch. The data is added once for this file and removed
// again, so the other suites see the seeded instance.
import type { Page } from "@playwright/test";
import {
  newApi,
  postJson,
  postMultipart,
  type Api,
} from "../support/api-client";
import { expectNoSeriousViolations } from "../support/a11y";
import { storageStatePath } from "../support/auth";
import { ensureFixtures, readFixture } from "../support/fixtures-media";
import { localeOptions } from "../support/locale";
import { expect, test } from "../support/test-fixture";

type Id = { id: number };

// The name sorts after the seeded categories and programs, so everything this
// file adds is at the end of every list.
const PREFIX = "Zz paged";
const CATEGORY = `${PREFIX} category`;
const PROGRAMS = 61;
const title = (n: number) => `${PREFIX} ${String(n).padStart(2, "0")}`;
const LAST = title(PROGRAMS);

const added: number[] = [];
/** Programs a single test creates; removed with the rest. */
const saved: number[] = [];
let categoryId = 0;

async function addContent(admin: Api): Promise<void> {
  categoryId = (
    await postJson<Id>(admin, "/api/meditation/categories", { name: CATEGORY })
  ).id;
  for (let n = 1; n <= PROGRAMS; n += 1) {
    const program = await postMultipart<Id>(admin, "/api/meditation/programs", {
      title: title(n),
    });
    added.push(program.id);
    await admin.put(`/api/meditation/programs/${program.id}/category`, {
      data: { category_id: categoryId },
    });
  }
}

test.beforeAll(async () => {
  const admin = await newApi(storageStatePath("admin"));
  await addContent(admin);
  await admin.dispose();
});

test.afterAll(async () => {
  const admin = await newApi(storageStatePath("admin"));
  for (const id of [...added, ...saved])
    await admin.delete(`/api/meditation/programs/${id}`);
  await admin.delete(`/api/meditation/categories/${categoryId}`);
  await admin.dispose();
});

const filterBox = (page: Page) =>
  page
    .getByRole("combobox", { name: /^(Show programs|Programları göster)$/ })
    .first();

async function choose(page: Page, name: string) {
  await filterBox(page).click();
  await page.getByRole("option", { name, exact: true }).click();
}

const programCards = (page: Page) => page.locator('main a[href*="?id="]');
/** A live region that holds this announcement. */
const announced = (page: Page, text: string | RegExp) =>
  page.locator("[aria-live]").filter({ hasText: text }).first();
/** Fails every batch after the first while `failing` says so. */
const failFurtherBatches = (page: Page, failing: () => boolean) =>
  page.route("**/api/meditation/programs?*", (route) =>
    failing() && route.request().headers()["list-cursor"]
      ? route.fulfill({ status: 500 })
      : route.continue(),
  );
const category = (page: Page) => page.getByRole("region", { name: CATEGORY });

test.describe("member", () => {
  test.use({
    storageState: storageStatePath("member"),
    viewport: { width: 1440, height: 900 },
  });

  test("the overview starts with a part of the programs", async ({ page }) => {
    await page.goto("/library/");
    await expect(programCards(page).first()).toBeVisible();
    await page.waitForLoadState("networkidle");

    expect(await programCards(page).count()).toBeLessThanOrEqual(80);
  });

  test("a card row loads further programs sideways", async ({ page }) => {
    await page.goto("/library/");
    const row = category(page).getByRole("list");
    await row.scrollIntoViewIfNeeded();
    await expect(row.getByRole("link")).not.toHaveCount(0);

    await expect
      .poll(async () => {
        await row.evaluate((list) => (list.scrollLeft = list.scrollWidth));
        return row.getByRole("link").count();
      })
      .toBe(PROGRAMS);
    await expect(row.getByRole("link", { name: LAST })).toBeVisible();
    await expect(
      category(page).getByRole("button", { name: /^Load more/ }),
    ).toHaveCount(0);
  });

  test("further category rows follow on scroll, in order", async ({ page }) => {
    const names = Array.from({ length: 7 }, (_, n) => `Zz row ${n + 1}`);
    const admin = await newApi(storageStatePath("admin"));
    const rows: number[] = [];
    try {
      for (const name of names) {
        const row = await postJson<Id>(admin, "/api/meditation/categories", {
          name,
        });
        rows.push(row.id);
        const program = await postMultipart<Id>(
          admin,
          "/api/meditation/programs",
          { title: `${name} program` },
        );
        saved.push(program.id);
        await admin.put(`/api/meditation/programs/${program.id}/category`, {
          data: { category_id: row.id },
        });
      }
      const first = page.waitForResponse((response) =>
        response.url().includes("/api/meditation/programs/groups"),
      );
      await page.goto("/library/");
      const answer = (await (await first).json()) as {
        items: unknown[];
        next: string | null;
      };
      expect(answer.items).toHaveLength(6);
      expect(answer.next).not.toBeNull();

      const sections = page.locator(
        'main section[aria-labelledby^="library-group-"]',
      );
      await expect
        .poll(async () => {
          await sections.last().scrollIntoViewIfNeeded();
          return page.getByRole("region", { name: names[6] }).count();
        })
        .toBe(1);
      const headings = await sections.locator("h2").allInnerTexts();
      expect(headings.filter((name) => names.includes(name.trim()))).toEqual(
        names,
      );
    } finally {
      for (const id of rows)
        await admin.delete(`/api/meditation/categories/${id}`);
      await admin.dispose();
    }
  });

  test("a chosen category lists every program once, to a stated end", async ({
    page,
  }) => {
    await page.goto("/library/");
    await choose(page, CATEGORY);

    await expect
      .poll(async () => {
        await programCards(page).last().scrollIntoViewIfNeeded();
        return programCards(page).count();
      })
      .toBe(PROGRAMS);
    await expect(page.getByText("End of list", { exact: true })).toBeVisible();
    const names = await programCards(page).evaluateAll((links) =>
      links.map((link) => link.getAttribute("href")),
    );
    expect(new Set(names).size).toBe(PROGRAMS);
  });

  test("Back and a reload keep every choice", async ({ page }) => {
    const admin = await newApi(storageStatePath("admin"));
    const loose = await postMultipart<Id>(admin, "/api/meditation/programs", {
      title: `${PREFIX} 00 uncategorized`,
    });
    saved.push(loose.id);
    await admin.dispose();
    const choices = [
      "Not started",
      "In progress",
      "Completed",
      "Favorites",
      "Uncategorized",
      CATEGORY,
    ];

    for (const choice of choices) {
      await page.goto("/library/");
      await choose(page, choice);
      await expect(filterBox(page), choice).toHaveText(choice);

      await page.getByRole("link", { name: "About" }).first().click();
      await expect(page).toHaveURL(/\/about\/$/);
      await page.goBack();
      await expect(filterBox(page), `${choice} after Back`).toHaveText(choice);

      await page.reload();
      await expect(filterBox(page), `${choice} reloaded`).toHaveText(choice);
    }
    await page.goto("/library/");
    await expect(filterBox(page)).toHaveText("All");
  });

  test("Back from a program keeps the choice", async ({ page }) => {
    await page.goto("/library/");
    await choose(page, CATEGORY);

    await programCards(page).first().click();
    await expect(page).toHaveURL(/\/program\/\?id=/);
    await page.goBack();

    await expect(filterBox(page)).toHaveText(CATEGORY);
  });

  test("a category that does not exist shows everything", async ({ page }) => {
    await page.goto("/library/?show=category-999999");

    await expect(filterBox(page)).toHaveText("All");
    await expect(programCards(page).first()).toBeVisible();
  });

  // FR-009, FR-010, FR-014, FR-015: the control stays focused through a
  // failure and the retry, and the announcements name both.
  test("a failed batch keeps focus, offers Try again and reaches the end", async ({
    page,
  }) => {
    let fail = true;
    await failFurtherBatches(page, () => fail);
    // A short page does not load by itself before the member scrolls.
    await page.setViewportSize({ width: 1440, height: 500 });
    await page.goto(`/library/?show=category-${categoryId}`);

    await expect
      .poll(async () => {
        await programCards(page).last().scrollIntoViewIfNeeded();
        return page.getByRole("button", { name: /^Try again: / }).count();
      })
      .toBe(1);
    const retry = page.getByRole("button", { name: /^Try again: / });
    const loaded = await programCards(page).count();
    expect(loaded).toBeGreaterThan(0);
    expect(loaded).toBeLessThan(PROGRAMS);

    await expect(
      announced(page, "Something went wrong on the server."),
    ).toBeAttached();
    await expectNoSeriousViolations(page, "library-batch-failed");

    fail = false;
    await retry.focus();
    await page.keyboard.press("Enter");
    await expect.poll(() => programCards(page).count()).toBeGreaterThan(loaded);
    await expect(announced(page, /more items? loaded/)).toBeAttached();
  });

  // FR-010, FR-013, FR-014, US4: the whole list by keyboard alone.
  test("a keyboard user passes a list without loading it, then finishes it", async ({
    page,
  }) => {
    await page.goto(`/library/?show=category-${categoryId}`);
    await expect(programCards(page)).not.toHaveCount(0);

    await programCards(page).first().focus();
    await page.keyboard.press("Shift+Tab");
    await page.keyboard.press("Tab");
    const loaded = await programCards(page).count();
    const more = page.getByRole("button", { name: /^Load more: / });
    for (let stop = 0; stop < loaded; stop += 1) {
      await page.keyboard.press("Tab");
    }
    await expect(more).toBeFocused();
    expect(await programCards(page).count()).toBe(loaded);

    await page.keyboard.press("Enter");
    await expect(page.getByText("End of list", { exact: true })).toBeFocused();
    await expect(programCards(page)).toHaveCount(PROGRAMS);
    await expectNoSeriousViolations(page, "library-list-end");
  });

  test.describe("phone", () => {
    test.use({ viewport: { width: 390, height: 844 } });

    test("a chosen category loads to its end by scrolling", async ({
      page,
    }) => {
      await page.goto(`/library/?show=category-${categoryId}`);

      await expect
        .poll(async () => {
          await programCards(page).last().scrollIntoViewIfNeeded();
          return programCards(page).count();
        })
        .toBe(PROGRAMS);
    });
  });

  test.describe("Turkish", () => {
    test.use(localeOptions("tr"));

    test("loading and failure are stated in Turkish", async ({ page }) => {
      let release = () => {};
      const held = new Promise<void>((resolve) => (release = resolve));
      await page.route("**/api/meditation/programs?*", async (route) => {
        if (!route.request().headers()["list-cursor"]) return route.continue();
        await held;
        await route.fulfill({ status: 500 });
      });
      await page.goto(`/library/?show=category-${categoryId}`);
      await expect(programCards(page)).not.toHaveCount(0);
      await programCards(page).last().scrollIntoViewIfNeeded();

      const more = page.getByRole("button", { name: /^Daha fazla yükle: / });
      await expect(more).toHaveAttribute("aria-busy", "true");
      await expectNoSeriousViolations(page, "library-batch-loading-tr");
      release();

      await expect(
        page.getByRole("button", { name: /^Tekrar dene: / }),
      ).toBeVisible();
      await expect(
        announced(page, "Sunucuda bir sorun oluştu."),
      ).toBeAttached();
    });

    test("the end of the list is stated in Turkish", async ({ page }) => {
      await page.goto(`/library/?show=category-${categoryId}`);

      await expect
        .poll(async () => {
          await programCards(page).last().scrollIntoViewIfNeeded();
          return programCards(page).count();
        })
        .toBe(PROGRAMS);
      await expect(
        page.getByText("Listenin sonu", { exact: true }),
      ).toBeVisible();
    });
  });
});

test.describe("admin", () => {
  test.use({ storageState: storageStatePath("admin") });

  const programsPanel = (page: Page) =>
    page.getByRole("region", { name: "Programs", exact: true });

  test("counts every program of a category, loaded or not", async ({
    page,
  }) => {
    await page.goto("/admin/meditations/");

    await expect(
      page.getByRole("button", { name: `${CATEGORY} (${PROGRAMS})` }),
    ).toBeVisible();
  });

  test("Load more reaches the last program, and editing keeps the list", async ({
    page,
  }) => {
    await page.goto("/admin/meditations/");
    const panel = programsPanel(page);
    const more = panel.getByRole("button", { name: "Load more: Programs" });
    await expect(more).toBeVisible();
    const last = panel.getByRole("button", { name: `Open ${LAST}` });
    await expect(last).toHaveCount(0);

    await expect
      .poll(async () => {
        if ((await more.count()) === 1) await more.click();
        return last.count();
      })
      .toBe(1);

    await panel
      .getByRole("button", { name: `More actions for ${LAST}` })
      .click();
    await page.getByRole("menuitem", { name: "Edit program" }).click();
    const dialog = page.getByRole("dialog");
    await dialog.getByLabel("Description").fill("Edited far down the list.");
    await dialog.getByRole("button", { name: "Save" }).click();
    await expect(dialog).toHaveCount(0);

    await expect(last).toBeVisible();
    await expect(panel.getByText("Edited far down the list.")).toBeVisible();
  });

  test("a saved program that is not loaded is named", async ({ page }) => {
    const name = `${PREFIX} 99 added`;
    await page.goto("/admin/meditations/");
    const panel = programsPanel(page);
    await panel.getByRole("button", { name: "Add program" }).click();
    const dialog = page.getByRole("dialog");
    await dialog.getByLabel("Title").fill(name);
    const created = page.waitForResponse(
      (response) =>
        response.request().method() === "POST" &&
        response.url().endsWith("/api/meditation/programs"),
    );
    await dialog.getByRole("button", { name: "Create program" }).click();
    saved.push(((await (await created).json()) as Id).id);

    await expect(
      panel.getByText(`“${name}” was saved.`, { exact: false }),
    ).toBeVisible();
  });

  test("a program added to a complete list is seen in it", async ({ page }) => {
    const admin = await newApi(storageStatePath("admin"));
    const loose = await postMultipart<Id>(admin, "/api/meditation/programs", {
      title: `${PREFIX} 00 loose`,
    });
    saved.push(loose.id);
    await admin.dispose();
    const name = `${PREFIX} 98 complete`;
    await page.goto("/admin/meditations/");
    await page.getByRole("button", { name: /^Uncategorized \(/ }).click();
    const panel = programsPanel(page);
    await expect(
      panel.getByRole("button", { name: `Open ${PREFIX} 00 loose` }),
    ).toBeVisible();
    await expect(
      panel.getByRole("button", { name: "Load more: Programs" }),
    ).toHaveCount(0);

    await panel.getByRole("button", { name: "Add program" }).click();
    const dialog = page.getByRole("dialog");
    await dialog.getByLabel("Title").fill(name);
    const created = page.waitForResponse(
      (response) =>
        response.request().method() === "POST" &&
        response.url().endsWith("/api/meditation/programs"),
    );
    await dialog.getByRole("button", { name: "Create program" }).click();
    saved.push(((await (await created).json()) as Id).id);

    await expect(
      panel.getByRole("button", { name: `Open ${name}` }),
    ).toBeVisible();
    await expect(panel.getByText("is not among the programs")).toHaveCount(0);
  });

  test("Enter in the program search sends nothing", async ({ page }) => {
    await page.goto(`/admin/meditations/${added[0]}/`);
    await page
      .getByRole("button", { name: /^Upload/ })
      .first()
      .click();
    const dialog = page.getByRole("dialog");
    await dialog.getByLabel("Name", { exact: true }).fill("Never sent");
    await dialog.locator('input[type="file"]').setInputFiles({
      name: "tone.mp3",
      mimeType: "audio/mpeg",
      buffer: readFixture(ensureFixtures().toneMp3),
    });
    let sent = 0;
    page.on("request", (request) => {
      if (request.method() === "POST") sent += 1;
    });

    await dialog.getByRole("searchbox").fill(LAST);
    await dialog.getByRole("searchbox").press("Enter");
    // A submit would have gone out before the search answers.
    await expect(dialog.getByRole("button", { name: LAST })).toBeVisible();

    await expect(dialog).toBeVisible();
    expect(sent).toBe(0);
  });

  test("an address of a program past the first batch opens it", async ({
    page,
  }) => {
    await page.goto(`/admin/meditations/${added.at(-1)}/`);

    await expect(
      page.getByRole("heading", { name: LAST, level: 2 }),
    ).toBeVisible();
  });

  test("the upload finds any program by searching", async ({ page }) => {
    await page.goto(`/admin/meditations/${added[0]}/`);
    await page
      .getByRole("button", { name: /^Upload/ })
      .first()
      .click();
    const dialog = page.getByRole("dialog");

    await dialog.getByRole("searchbox").fill(LAST);
    await dialog.getByRole("button", { name: LAST }).click();

    await expect(dialog.getByText(`Chosen program: ${LAST}`)).toBeVisible();
  });

  test("the programs a meditation can join leave out its own", async ({
    page,
  }) => {
    const own = added.at(-1)!;
    const admin = await newApi(storageStatePath("admin"));
    const meditation = await postMultipart<Id>(admin, "/api/meditation/audio", {
      name: `${PREFIX} meditation`,
      program_id: String(own),
      file: {
        name: "tone.mp3",
        mimeType: "audio/mpeg",
        buffer: readFixture(ensureFixtures().toneMp3),
      },
    });

    await page.goto(`/admin/meditations/${own}/`);
    await page
      .getByRole("button", { name: `More actions for ${PREFIX} meditation` })
      .click();
    await page
      .getByRole("menuitem", { name: "Add to another program" })
      .click();
    const dialog = page.getByRole("dialog");
    // Narrow enough for one batch, and it matches the meditation's program.
    await dialog.getByRole("searchbox").fill(`${PREFIX} 6`);

    const before = title(60);
    await expect(dialog.getByRole("button", { name: before })).toBeAttached();
    await expect(dialog.getByRole("button", { name: LAST })).toHaveCount(0);

    await admin.delete(`/api/meditation/${meditation.id}`);
    await admin.dispose();
  });
});
