// The note written when a meditation ends is always a new one (0009 FR-120).
import type { Page } from "@playwright/test";
import { getAllItems, postJson } from "../support/api-client";
import { loginApi } from "../support/auth";
import {
  createFreshUser,
  deleteUser,
  signInFresh,
} from "../support/fresh-user";
import { openPlayer, seekToEnd, startPlaying } from "../support/player";
import { readSeed } from "../support/seed-content";
import { expect, test } from "../support/test-fixture";

type Note = { text: string };

let user: Awaited<ReturnType<typeof createFreshUser>>;
let meditationId = 0;
test.use({ storageState: { cookies: [], origins: [] } });

test.beforeEach(async ({ context }) => {
  meditationId = readSeed().programs.withCover.meditations[0].id;
  user = await createFreshUser("note");
  await signInFresh(context, user.email, user.password);
});
test.afterEach(async () => {
  await deleteUser(user.id);
});

const notesPath = () => `/api/meditation/${meditationId}/notes`;

async function storedTexts(): Promise<string[]> {
  const member = await loginApi(user.email, user.password);
  const notes = await getAllItems<Note>(member, notesPath());
  await member.dispose();
  return notes.map((note) => note.text);
}

/** Plays the meditation to its end and returns the dialog that opens. */
async function finishMeditation(page: Page) {
  await openPlayer(page, meditationId);
  await startPlaying(page);
  await seekToEnd(page);
  const dialog = page.getByRole("dialog", { name: "Well done" });
  await expect(dialog).toBeVisible();
  await expect(dialog.getByRole("textbox")).toHaveValue("");
  return dialog;
}

test("every close with text adds a note, and earlier ones stay", async ({
  page,
}) => {
  const member = await loginApi(user.email, user.password);
  await postJson(member, notesPath(), { text: "an old thought" });
  await member.dispose();

  const first = await finishMeditation(page);
  await first.getByRole("textbox").fill("a first thought");
  await first.getByRole("button", { name: /^Continue/ }).click();
  await page.waitForURL(/\/(program|library)\//);

  const second = await finishMeditation(page);
  await second.getByRole("textbox").fill("a second thought");
  await page.keyboard.press("Escape");
  await expect(second).toHaveCount(0);
  const notes = page.getByRole("region", { name: "Notes" });
  await expect(notes.getByRole("listitem")).toHaveCount(3);
  await expect(notes.getByRole("listitem").first()).toContainText(
    "a second thought",
  );

  const third = await finishMeditation(page);
  await page.keyboard.press("Escape");
  await expect(third).toHaveCount(0);
  expect(await storedTexts()).toEqual([
    "a second thought",
    "a first thought",
    "an old thought",
  ]);
});

test("a note that cannot be saved is said so and kept, never trapping", async ({
  page,
}) => {
  let refuse = true;
  await page.route(`**${notesPath()}`, (route) =>
    refuse && route.request().method() === "POST"
      ? route.fulfill({ status: 500, body: "" })
      : route.continue(),
  );
  const notSaved = (dialog: ReturnType<Page["getByRole"]>) =>
    dialog.getByRole("alert").filter({ hasText: "The note was not saved" });

  const first = await finishMeditation(page);
  await first.getByRole("textbox").fill("kept for another try");
  await first.getByRole("button", { name: /^Continue/ }).click();
  await expect(notSaved(first)).toBeVisible();
  await expect(first.getByRole("textbox")).toHaveValue("kept for another try");
  await expect(page).toHaveURL(/\/player\//);

  refuse = false;
  await first.getByRole("button", { name: /^Continue/ }).click();
  await page.waitForURL(/\/(program|library)\//);

  refuse = true;
  const second = await finishMeditation(page);
  await second.getByRole("textbox").fill("let go");
  await page.keyboard.press("Escape");
  await expect(notSaved(second)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(second).toHaveCount(0);

  expect(await storedTexts()).toEqual(["kept for another try"]);
});

test("closing during a slow save waits, then says it failed", async ({
  page,
}) => {
  let release = () => {};
  const held = new Promise<void>((resolve) => (release = resolve));
  await page.route(`**${notesPath()}`, async (route) => {
    if (route.request().method() !== "POST") return route.continue();
    await held;
    await route.fulfill({ status: 500, body: "" });
  });

  const dialog = await finishMeditation(page);
  await dialog.getByRole("textbox").fill("slow to save");
  await page.keyboard.press("Escape");
  const proceed = dialog.getByRole("button", { name: /^Continue/ });
  await expect(proceed).toHaveAttribute("aria-busy", "true");
  await expect(page.locator("[data-live-announcer]")).toContainText(
    "Saving note",
  );
  await page.keyboard.press("Escape");
  await expect(dialog).toBeVisible();

  release();
  await expect(dialog.getByRole("alert")).toContainText(
    "The note was not saved",
  );
  await expect(dialog.getByRole("textbox")).toHaveValue("slow to save");
  await expect(proceed).not.toHaveAttribute("aria-busy", "true");
});

test("a save with no answer counts as failed and shows what was stored", async ({
  page,
}) => {
  // The server takes the note; its answer never arrives.
  await page.route(`**${notesPath()}`, async (route) => {
    if (route.request().method() !== "POST") return route.continue();
    await route.fetch();
  });

  const dialog = await finishMeditation(page);
  await dialog.getByRole("textbox").fill("stored, never answered");
  const proceed = dialog.getByRole("button", { name: /^Continue/ });
  await proceed.press("Enter");
  await expect(dialog.getByRole("alert")).toContainText(
    "The note was not saved",
    { timeout: 15_000 },
  );
  await expect(proceed).toBeFocused();

  await page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
  await expect(page.getByRole("region", { name: "Notes" })).toContainText(
    "stored, never answered",
  );
});
