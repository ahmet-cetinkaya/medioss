// Spec 0017 US6: a program longer than one batch and more notes than one
// batch. The data is added once for this file and removed again, so the other
// suites see the seeded instance.
import type { Locator } from "@playwright/test";
import {
  expectOk,
  getAllItems,
  newApi,
  postJson,
  postMultipart,
  type Api,
} from "../support/api-client";
import { loginApi, storageStatePath } from "../support/auth";
import { ensureFixtures, readFixture } from "../support/fixtures-media";
import {
  createFreshUser,
  deleteUser,
  signInFresh,
} from "../support/fresh-user";
import { expect, test } from "../support/test-fixture";

type Member = { id: number; name: string };

// Twenty moves read one further each and must not reach the end.
const MEDITATIONS = 72;
const BATCH = 50;
const NOTES = 56;
const name = (n: number) => `Zz part ${String(n).padStart(2, "0")}`;
const TITLE = "Zz long program";

const meditations: number[] = [];
let programId = 0;

test.beforeAll(async () => {
  test.setTimeout(5 * 60_000);
  const admin = await newApi(storageStatePath("admin"));
  programId = (
    await postMultipart<{ id: number }>(admin, "/api/meditation/programs", {
      title: TITLE,
    })
  ).id;
  for (let n = 1; n <= MEDITATIONS; n += 1) {
    const added = await postMultipart<{ id: number }>(
      admin,
      "/api/meditation/audio",
      {
        name: name(n),
        program_id: String(programId),
        file: {
          name: "tone.mp3",
          mimeType: "audio/mpeg",
          buffer: readFixture(ensureFixtures().toneMp3),
        },
      },
    );
    meditations.push(added.id);
  }
  await admin.dispose();
});

test.afterAll(async () => {
  const admin = await newApi(storageStatePath("admin"));
  for (const id of meditations) await admin.delete(`/api/meditation/${id}`);
  await admin.delete(`/api/meditation/programs/${programId}`);
  await admin.dispose();
});

const serverOrder = async (admin: Api) =>
  (
    await getAllItems<Member>(
      admin,
      `/api/meditation/programs/${programId}/members`,
    )
  ).map((member) => member.name);

/** Scrolls the last of `rows` into view until there are `count` of them. */
async function loadRows(rows: Locator, count: number) {
  await expect
    .poll(async () => {
      await rows.last().scrollIntoViewIfNeeded();
      return rows.count();
    })
    .toBe(count);
}

test.describe("member", () => {
  let user: Awaited<ReturnType<typeof createFreshUser>>;
  test.use({
    storageState: { cookies: [], origins: [] },
    viewport: { width: 1440, height: 900 },
  });

  test.beforeEach(async ({ context }) => {
    user = await createFreshUser("parts");
    await signInFresh(context, user.email, user.password);
  });
  test.afterEach(async () => {
    await deleteUser(user.id);
  });

  test("the main action and the continue card name a meditation that is not loaded", async ({
    page,
  }) => {
    const member = await loginApi(user.email, user.password);
    const progressed = async (url: string, data: object, put = false) =>
      expectOk(
        await (put ? member.put(url, { data }) : member.post(url, { data })),
        url,
      );
    for (const id of meditations.slice(0, BATCH + 2))
      await progressed(
        `/api/meditation/${id}/completed`,
        { completed: true },
        true,
      );
    await progressed(
      `/api/meditation/${meditations[BATCH + 2]}/playback-state`,
      { position_ms: 5000 },
    );

    await page.goto(`/program/?id=${programId}`);
    const action = page.getByRole("link", { name: "Continue", exact: true });
    await expect(action).toHaveAttribute(
      "href",
      new RegExp(`/player/${meditations[BATCH + 2]}/$`),
    );

    const card = (n: number) =>
      page.getByRole("link", { name: new RegExp(name(n)) }).first();
    await page.goto("/");
    await expect(card(BATCH + 3)).toBeVisible();

    // Finished, the card names the next unfinished one.
    await progressed(
      `/api/meditation/${meditations[BATCH + 2]}/completed`,
      { completed: true },
      true,
    );
    await member.dispose();
    await page.reload();
    await expect(card(BATCH + 4)).toBeVisible();
  });

  test("meditations and notes load in batches to the last one", async ({
    page,
  }) => {
    const member = await loginApi(user.email, user.password);
    for (let n = 1; n <= NOTES; n += 1)
      await postJson(member, `/api/meditation/${meditations[0]}/notes`, {
        text: `note ${n}.`,
      });
    await member.dispose();

    await page.goto(`/program/?id=${programId}`);
    const sessions = page.getByRole("region", { name: "Sessions" });
    await expect(sessions.getByRole("listitem")).toHaveCount(BATCH);
    await loadRows(sessions.getByRole("listitem"), MEDITATIONS);
    await expect(sessions.getByText("End of list")).toBeVisible();

    await page.goto(`/player/${meditations[0]}/`);
    const notes = page.getByRole("region", { name: "Notes" });
    await expect(notes.getByText(`note ${NOTES}.`)).toBeVisible();
    await expect(notes.getByRole("listitem")).toHaveCount(BATCH);
    await loadRows(notes.getByRole("listitem"), NOTES);

    // A new note shows first and the loaded part stays. The next one can be
    // typed while the list is still being read again.
    let release = () => {};
    const held = new Promise<void>((resolve) => (release = resolve));
    await page.route(/\/notes(\?|$)/, async (route) => {
      if (route.request().method() === "GET") await held;
      await route.continue();
    });
    const field = notes.getByRole("textbox");
    await field.fill("the newest note.");
    await notes.getByRole("button", { name: "Add note" }).click();
    await expect(field).toHaveValue("");
    await field.fill("typed while saving.");
    release();
    await expect(notes.getByRole("listitem")).toHaveCount(NOTES + 1);
    await expect(field).toHaveValue("typed while saving.");

    // A deleted note leaves the loaded part as long as it was (FR-032).
    await notes
      .getByRole("listitem")
      .last()
      .getByRole("button", { name: "Delete note" })
      .click();
    await page
      .getByRole("alertdialog")
      .getByRole("button", { name: "Delete note" })
      .click();
    await expect(notes.getByRole("listitem")).toHaveCount(NOTES);
    await expect(notes.getByRole("listitem").first()).toContainText(
      "the newest note.",
    );
    await expect(notes.getByRole("listitem").first()).toContainText(
      "the newest note.",
    );
  });
});

test.describe("admin", () => {
  test.use({
    storageState: storageStatePath("admin"),
    viewport: { width: 1440, height: 900 },
  });

  test("moves in a program that is not fully loaded keep the order of all others", async ({
    page,
  }) => {
    const admin = await newApi(storageStatePath("admin"));
    const expected = await serverOrder(admin);
    await page.goto(`/admin/meditations/${programId}/`);
    const rows = page.locator('li[id*="-row-"]');
    await expect(rows).toHaveCount(BATCH);

    const row = (title: string) => rows.filter({ hasText: title });
    const move = async (title: string, direction: "up" | "down") => {
      const from = expected.indexOf(title);
      const to = from + (direction === "up" ? -1 : 1);
      [expected[from], expected[to]] = [expected[to], expected[from]];
      await page
        .getByRole("button", { name: `Move ${title} ${direction}` })
        .press("Enter");
      await expect(row(title)).toContainText(`${to + 1} of ${MEDITATIONS}`);
      await expect(
        page.getByRole("button", { name: `Move ${title} ${direction}` }),
      ).toBeEnabled();
    };

    // PB-7: only the program's first cannot move up, and the last loaded one can
    // still move down.
    await expect(
      page.getByRole("button", { name: `Move ${expected[0]} up` }),
    ).toBeDisabled();
    await expect(
      page.getByRole("button", { name: `Move ${expected[BATCH - 1]} down` }),
    ).toBeEnabled();

    // The last loaded one goes past the loaded end and stays in view.
    const lastLoaded = expected[BATCH - 1];
    const firstMove = page.waitForRequest(/\/move$/);
    await move(lastLoaded, "down");
    expect((await firstMove).postDataJSON().neighbor_id).toBeNull();
    await expect.poll(() => rows.count()).toBeGreaterThan(BATCH);
    // The first one, and then enough others for twenty moves in all.
    await move(expected[0], "down");
    for (let n = 0; n < 18; n += 1)
      await move(lastLoaded, n % 2 === 0 ? "up" : "down");

    expect(await rows.count()).toBeLessThan(MEDITATIONS);
    expect(await serverOrder(admin)).toEqual(expected);
    const shown = await rows.allInnerTexts();
    expect(shown.map((text) => text.split("\n")[0].trim())).toEqual(
      expected.slice(0, shown.length),
    );
    await admin.dispose();
  });

  test("a move is refused when the neighbor changed, and nothing changes", async ({
    page,
  }) => {
    const admin = await newApi(storageStatePath("admin"));
    const before = await serverOrder(admin);
    await page.goto(`/admin/meditations/${programId}/`);
    const rows = page.locator('li[id*="-row-"]');
    await expect(rows).toHaveCount(BATCH);

    // Another admin moves the neighbor away.
    const [first, neighbor] = before;
    const ids = await getAllItems<Member>(
      admin,
      `/api/meditation/programs/${programId}/members`,
    );
    const move = (member: Member, direction: "up" | "down") =>
      admin.post(
        `/api/meditation/programs/${programId}/members/${member.id}/move`,
        { data: { direction, neighbor_id: null } },
      );
    await move(ids[1], "down");
    const changed = await serverOrder(admin);

    await page.getByRole("button", { name: `Move ${first} down` }).click();

    await expect(
      page.getByRole("alert").filter({ hasText: "nothing was moved" }),
    ).toBeVisible();
    await expect(rows.nth(2)).toContainText(neighbor);
    expect(await serverOrder(admin)).toEqual(changed);

    await move(ids[1], "up");
    expect(await serverOrder(admin)).toEqual(before);
    await admin.dispose();
  });

  test("a move after others changed the program says where it went, and keeps focus", async ({
    page,
  }) => {
    const admin = await newApi(storageStatePath("admin"));
    const members = await getAllItems<Member>(
      admin,
      `/api/meditation/programs/${programId}/members`,
    );
    const remove = async (member: Member) =>
      expectOk(
        await admin.delete(
          `/api/meditation/programs/${programId}/members/${member.id}`,
        ),
        "remove",
      );
    await page.goto(`/admin/meditations/${programId}/`);
    await expect(page.locator('li[id*="-row-"]')).toHaveCount(BATCH);
    const press = (member: Member) =>
      page
        .getByRole("button", { name: `Move ${member.name} down` })
        .press("Enter");

    // One above is removed: the sixth is the fifth now and moves to the sixth.
    await remove(members[2]);
    await press(members[5]);
    await expect(
      page
        .locator("[aria-live]")
        .filter({ hasText: `“${members[5].name}” moved to position 6.` }),
    ).toBeAttached();

    await remove(members[0]);
    await press(members[0]);
    await expect(
      page.getByRole("alert").filter({ hasText: "no longer in the program" }),
    ).toBeVisible();
    await expect(
      page.getByRole("heading", { name: new RegExp(TITLE) }),
    ).toBeFocused();
    await admin.dispose();
  });

  test("a meditation added past the loaded part is confirmed in a message", async ({
    page,
  }) => {
    const admin = await newApi(storageStatePath("admin"));
    const extra = "Zz part extra";
    const other = await postMultipart<{ id: number }>(
      admin,
      "/api/meditation/programs",
      { title: "Zz other program" },
    );
    const { id } = await postMultipart<{ id: number }>(
      admin,
      "/api/meditation/audio",
      {
        name: extra,
        program_id: String(other.id),
        file: {
          name: "tone.mp3",
          mimeType: "audio/mpeg",
          buffer: readFixture(ensureFixtures().toneMp3),
        },
      },
    );
    meditations.push(id);

    await page.goto(`/admin/meditations/${programId}/`);
    const rows = page.locator('li[id*="-row-"]');
    await expect(rows).toHaveCount(BATCH);
    await page
      .getByRole("button", { name: "Add existing meditation" })
      .first()
      .click();
    const dialog = page.getByRole("dialog");
    await dialog.getByRole("searchbox").fill(extra);
    await dialog
      .getByRole("button", { name: new RegExp(`^${extra} `) })
      .click();

    // Shown on the page and, separately, told to a screen reader.
    const saved = `“${extra}” was saved. It is not among`;
    await expect(page.locator("#main").getByText(saved)).toBeVisible();
    await expect(page.locator("[data-live-announcer]")).toContainText(saved);
    // Read again one further than before; the new last one is still beyond it.
    await expect(rows).toHaveCount(BATCH + 1);
    await expect(rows.filter({ hasText: extra })).toHaveCount(0);
    await admin.delete(`/api/meditation/programs/${other.id}`);
    await admin.dispose();
  });
});
