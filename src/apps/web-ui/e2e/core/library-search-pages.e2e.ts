// Spec 0017 US3 and US11: search, tags, favorites and the admin's meditation
// lists on more meditations than one batch. The data is added once for this
// file and removed again, so the other suites see the seeded instance.
import type { Page } from "@playwright/test";
import {
  newApi,
  postJson,
  postMultipart,
  type Api,
} from "../support/api-client";
import { storageStatePath } from "../support/auth";
import { ensureFixtures, readFixture } from "../support/fixtures-media";
import { expect, test } from "../support/test-fixture";

type Id = { id: number };

// Sorts after the seeded names, so these are at the end of every list.
const PREFIX = "Zz found";
const MEDITATIONS = 61;
const name = (n: number) => `${PREFIX} ${String(n).padStart(2, "0")}`;
const LAST = name(MEDITATIONS);

const meditations: number[] = [];
let programId = 0;

async function upload(admin: Api, title: string): Promise<number> {
  const added = await postMultipart<Id>(admin, "/api/meditation/audio", {
    name: title,
    program_id: String(programId),
    file: {
      name: "tone.mp3",
      mimeType: "audio/mpeg",
      buffer: readFixture(ensureFixtures().toneMp3),
    },
  });
  return added.id;
}

test.beforeAll(async () => {
  test.setTimeout(5 * 60_000);
  const admin = await newApi(storageStatePath("admin"));
  programId = (
    await postMultipart<Id>(admin, "/api/meditation/programs", {
      title: `${PREFIX} program`,
    })
  ).id;
  for (let n = 1; n <= MEDITATIONS; n += 1) {
    const id = await upload(admin, name(n));
    meditations.push(id);
    // Without a program, for the admin's list of those.
    await admin.delete(`/api/meditation/programs/${programId}/members/${id}`);
  }
  await admin.dispose();
});

test.afterAll(async () => {
  const admin = await newApi(storageStatePath("admin"));
  for (const id of meditations) await admin.delete(`/api/meditation/${id}`);
  await admin.delete(`/api/meditation/programs/${programId}`);
  await admin.dispose();
});

const resultCards = (page: Page) => page.locator('main a[href^="/player/"]');
const loadToEnd = async (page: Page) => {
  await expect
    .poll(async () => {
      await resultCards(page).last().scrollIntoViewIfNeeded();
      return resultCards(page).count();
    })
    .toBe(MEDITATIONS);
};

test.describe("member", () => {
  test.use({
    storageState: storageStatePath("member"),
    viewport: { width: 1440, height: 900 },
  });

  test("a search finds a meditation that is not loaded", async ({ page }) => {
    await page.goto(`/library/?q=${encodeURIComponent(LAST)}`);

    await expect(resultCards(page)).toHaveCount(1);
    await expect(resultCards(page)).toContainText(LAST);
  });

  test("a search shows its results while the categories cannot be read", async ({
    page,
  }) => {
    await page.route("**/api/meditation/categories*", (route) =>
      route.fulfill({ status: 500 }),
    );
    await page.goto(`/library/?q=${encodeURIComponent(LAST)}`);

    await expect(resultCards(page)).toHaveCount(1);
  });

  test("a chosen tag stays while the tags are tried again", async ({
    page,
  }) => {
    const admin = await newApi(storageStatePath("admin"));
    const tag = await postJson<Id>(admin, "/api/meditation/tags", {
      name: `${PREFIX} kept tag`,
    });
    try {
      await admin.put(`/api/meditation/meditations/${meditations[0]}/tags`, {
        data: { tag_ids: [tag.id] },
      });
      let failing = true;
      await page.route("**/api/meditation/library/tags*", (route) =>
        failing ? route.fulfill({ status: 500 }) : route.continue(),
      );
      await page.goto(`/library/?tag=${tag.id}`);
      await expect(resultCards(page)).toHaveCount(1);

      failing = false;
      await page.getByRole("button", { name: "Retry" }).click();

      await expect(
        page.getByRole("checkbox", { name: `${PREFIX} kept tag` }),
      ).toBeChecked();
      await expect(resultCards(page)).toHaveCount(1);
    } finally {
      await admin.delete(`/api/meditation/tags/${tag.id}`);
      await admin.dispose();
    }
  });

  test("the number of all matches is announced, and all can be reached", async ({
    page,
  }) => {
    await page.goto(`/library/?q=${encodeURIComponent(PREFIX)}`);

    await expect(
      page
        .locator("[aria-live]")
        .filter({ hasText: `${MEDITATIONS} meditations found` }),
    ).toBeAttached();
    expect(await resultCards(page).count()).toBeLessThan(MEDITATIONS);
    await loadToEnd(page);
  });

  test("batches that load by themselves do not replace the number of matches", async ({
    page,
  }) => {
    // Tall enough for the second batch to load without any scrolling.
    await page.setViewportSize({ width: 1440, height: 6000 });
    await page.goto(`/library/?q=${encodeURIComponent(PREFIX)}`);

    await expect(resultCards(page)).toHaveCount(MEDITATIONS);
    await expect(page.locator("[data-live-announcer]")).toContainText(
      `${MEDITATIONS} meditations found`,
    );
  });

  test("every tag in use is offered and filters the whole library", async ({
    page,
  }) => {
    const admin = await newApi(storageStatePath("admin"));
    const tags: number[] = [];
    try {
      for (let n = 1; n <= 55; n += 1) {
        const tag = await postJson<Id>(admin, "/api/meditation/tags", {
          name: `${PREFIX} tag ${String(n).padStart(2, "0")}`,
        });
        tags.push(tag.id);
      }
      // Ten is the most one meditation carries.
      for (let group = 0; group < 6; group += 1) {
        const id = meditations[meditations.length - 1 - group];
        await admin.put(`/api/meditation/meditations/${id}/tags`, {
          data: { tag_ids: tags.slice(group * 10, group * 10 + 10) },
        });
      }

      await page.goto("/library/");
      await expect(
        page.getByRole("checkbox", { name: new RegExp(`^${PREFIX} tag`) }),
      ).toHaveCount(55);

      await page.getByRole("checkbox", { name: `${PREFIX} tag 01` }).check();
      await expect(resultCards(page)).toHaveCount(1);
      await expect(resultCards(page)).toContainText(LAST);
    } finally {
      for (const id of tags) await admin.delete(`/api/meditation/tags/${id}`);
      await admin.dispose();
    }
  });

  test("favorites load in batches to the last one", async ({ page }) => {
    const member = await newApi(storageStatePath("member"));
    try {
      for (const id of meditations)
        await member.put(`/api/meditation/${id}/favorite`);

      await page.goto("/library/?show=favorites");
      const rows = page.getByRole("link", { name: new RegExp(PREFIX) });
      await expect(rows).not.toHaveCount(0);

      await expect
        .poll(async () => {
          await rows.last().scrollIntoViewIfNeeded();
          return page.getByRole("link", { name: `Play ${LAST}` }).count();
        })
        .toBe(1);
    } finally {
      for (const id of meditations)
        await member.delete(`/api/meditation/${id}/favorite`);
      await member.dispose();
    }
  });
});

test.describe("admin", () => {
  test.use({ storageState: storageStatePath("admin") });

  const unassigned = (page: Page) =>
    page.getByRole("region", { name: "Meditations without a program" });

  test("every meditation without a program can be reached", async ({
    page,
  }) => {
    await page.goto("/admin/meditations/");
    const panel = unassigned(page);
    const last = panel.getByRole("button", {
      name: `More actions for ${LAST}`,
    });
    await expect(panel.getByRole("listitem")).not.toHaveCount(0);

    await expect
      .poll(async () => {
        await panel.getByRole("listitem").last().scrollIntoViewIfNeeded();
        return last.count();
      })
      .toBe(1);
  });

  test("the picker loads by itself again once the keyboard is back in the search", async ({
    page,
  }) => {
    await page.goto(`/admin/meditations/${programId}/`);
    await page
      .getByRole("button", { name: "Add existing meditation" })
      .first()
      .click();
    const dialog = page.getByRole("dialog");
    const offered = dialog.getByRole("listitem");
    await expect(offered).toHaveCount(50);

    await dialog.getByRole("searchbox").focus();
    await page.keyboard.press("Tab");
    await expect(offered.first().getByRole("button")).toBeFocused();
    await page.keyboard.press("Shift+Tab");
    await expect(dialog.getByRole("searchbox")).toBeFocused();

    await expect
      .poll(async () => {
        await offered.last().scrollIntoViewIfNeeded();
        return offered.count();
      })
      .toBeGreaterThan(50);
  });

  test("the picker finds any meditation and leaves out members", async ({
    page,
  }) => {
    const admin = await newApi(storageStatePath("admin"));
    await admin.post(`/api/meditation/programs/${programId}/members`, {
      data: { meditation_id: meditations[0] },
    });
    try {
      await page.goto(`/admin/meditations/${programId}/`);
      await page
        .getByRole("button", { name: "Add existing meditation" })
        .first()
        .click();
      const dialog = page.getByRole("dialog");
      const offered = (title: string) =>
        dialog.getByRole("button", { name: new RegExp(`^${title} `) });

      await dialog.getByRole("searchbox").fill(LAST);
      await expect(offered(LAST)).toBeVisible();

      await dialog.getByRole("searchbox").fill(name(1));
      await expect(dialog.getByText("No meditations match")).toBeVisible();
      await expect(offered(name(1))).toHaveCount(0);
    } finally {
      await admin.delete(
        `/api/meditation/programs/${programId}/members/${meditations[0]}`,
      );
      await admin.dispose();
    }
  });
});
