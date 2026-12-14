// The article editor's Markdown toolbar: buttons, shortcuts and preview toggle.
import { newApi, postJson } from "../support/api-client";
import { storageStatePath } from "../support/auth";
import { ensureFixtures } from "../support/fixtures-media";
import { localeOptions } from "../support/locale";
import { expect, test } from "../support/test-fixture";
import { articlesAdminMessages as m } from "../../src/lib/screens/articles/articles.messages";

const UPLOAD_TIMEOUT_MS = 20_000;

test.use({ storageState: storageStatePath("admin") });

async function ensureCategory(): Promise<void> {
  const admin = await newApi(storageStatePath("admin"));
  await postJson(admin, "/api/articles/categories", {
    name: `Toolbar ${Date.now()}`,
  });
  await admin.dispose();
}

test.beforeAll(ensureCategory);

test("toolbar buttons and shortcuts format the selected text", async ({
  page,
}) => {
  await page.goto("/admin/articles/");
  await page.getByRole("button", { name: m.newArticle.en }).click();
  const body = page.getByLabel(m.bodyLabel.en);
  const toolbar = page.getByRole("group", { name: m.formatToolbar.en });
  await expect(toolbar).toBeVisible();

  await body.fill("word");
  await body.selectText();
  await toolbar.getByRole("button", { name: m.formatBold.en }).click();
  await expect(body).toHaveValue("**word**");
  await expect(body).toBeFocused();

  await body.fill("word");
  await body.selectText();
  await body.press("Control+i");
  await expect(body).toHaveValue("*word*");

  await body.fill("item");
  await toolbar.getByRole("button", { name: m.formatList.en }).click();
  await expect(body).toHaveValue("- item");
  await expect(page.locator(".article-body li")).toHaveText("item");

  await expect(
    toolbar.getByRole("button", { name: m.formatBold.en }),
  ).toHaveAttribute("aria-keyshortcuts", "Control+B Meta+B");
});

test("the media icon buttons upload a file and embed it at the caret", async ({
  page,
}) => {
  await page.goto("/admin/articles/");
  await page.getByRole("button", { name: m.newArticle.en }).click();
  const body = page.getByLabel(m.bodyLabel.en);
  const toolbar = page.getByRole("group", { name: m.formatToolbar.en });
  await body.fill("before after");
  // The caret sits between the two words.
  await body.evaluate((field: HTMLTextAreaElement) =>
    field.setSelectionRange(6, 6),
  );

  for (const label of [m.insertImage, m.insertAudio, m.insertVideo]) {
    await expect(toolbar.getByRole("button", { name: label.en })).toBeVisible();
  }
  const chooser = page.waitForEvent("filechooser");
  await toolbar.getByRole("button", { name: m.insertImage.en }).click();
  await (await chooser).setFiles(ensureFixtures().coverPng);
  // The upload goes through the server's image check, which can take longer
  // than the default 5 s on a busy CI runner.
  await expect(body).toHaveValue(
    /^before\n\n!\[\]\(media:\/\/\d+\)\n\n after$/,
    { timeout: UPLOAD_TIMEOUT_MS },
  );
});

test("Ctrl+Z undoes a formatting action", async ({ page }) => {
  await page.goto("/admin/articles/");
  await page.getByRole("button", { name: m.newArticle.en }).click();
  const body = page.getByLabel(m.bodyLabel.en);
  const toolbar = page.getByRole("group", { name: m.formatToolbar.en });

  await body.fill("hello");
  await body.selectText();
  await toolbar.getByRole("button", { name: m.formatBold.en }).click();
  await expect(body).toHaveValue("**hello**");

  await body.press("Control+z");
  await expect(body).toHaveValue("hello");
});

test("removing a format and a no-op format keep the text intact", async ({
  page,
}) => {
  await page.goto("/admin/articles/");
  await page.getByRole("button", { name: m.newArticle.en }).click();
  const body = page.getByLabel(m.bodyLabel.en);
  const toolbar = page.getByRole("group", { name: m.formatToolbar.en });

  await body.fill("**hello**");
  await body.evaluate((field: HTMLTextAreaElement) =>
    field.setSelectionRange(2, 7),
  );
  await toolbar.getByRole("button", { name: m.formatBold.en }).click();
  await expect(body).toHaveValue("hello");
  await body.press("Control+z");
  await expect(body).toHaveValue("**hello**");

  // Blank lines get no list prefix, so this changes nothing and must not
  // delete the last character.
  await body.fill("a\n\n\nb");
  await body.evaluate((field: HTMLTextAreaElement) =>
    field.setSelectionRange(2, 4),
  );
  await toolbar.getByRole("button", { name: m.formatList.en }).click();
  await expect(body).toHaveValue("a\n\n\nb");
});

test("the preview toggle hides and shows the preview", async ({ page }) => {
  await page.goto("/admin/articles/");
  await page.getByRole("button", { name: m.newArticle.en }).click();
  const heading = page.getByRole("heading", { name: m.previewHeading.en });
  const toggle = page.getByRole("button", { name: m.previewToggle.en });

  await expect(heading).toBeVisible();
  await expect(toggle).toHaveAttribute("aria-pressed", "true");
  await toggle.click();
  await expect(heading).toBeHidden();
  await expect(toggle).toHaveAttribute("aria-pressed", "false");
});

test.describe("Turkish", () => {
  test.use(localeOptions("tr"));

  test("toolbar buttons carry Turkish names", async ({ page }) => {
    await page.goto("/admin/articles/");
    await page.getByRole("button", { name: m.newArticle.tr }).click();
    const toolbar = page.getByRole("group", { name: m.formatToolbar.tr });
    for (const label of [
      m.formatBold,
      m.formatItalic,
      m.formatHeading,
      m.formatLink,
      m.formatList,
      m.formatQuote,
      m.formatCode,
      m.previewToggle,
    ]) {
      await expect(
        toolbar.getByRole("button", { name: label.tr }),
      ).toBeVisible();
    }
  });
});
