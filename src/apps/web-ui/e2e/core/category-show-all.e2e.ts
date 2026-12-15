// Category choices in the Library dropdown and "Show all" on the category
// headings: a chosen category lists its programs or articles in normal flow
// (no sideways scrolling); the overview keeps one sideways row per category.
import { newApi, postJson } from "../support/api-client";
import { storageStatePath } from "../support/auth";
import { localeOptions } from "../support/locale";
import { readSeed } from "../support/seed-content";
import { expect, test } from "../support/test-fixture";

type Id = { id: number };

test.use({ storageState: storageStatePath("member") });

test("Library: Show all picks a category and lists it as a grid; All brings the rows back", async ({
  page,
}) => {
  const seed = readSeed();
  const program = seed.programs.withCover;
  const category = Object.values(seed.meditationCategories).find(
    (candidate) => candidate.id === program.categoryId,
  );
  expect(category, "the seeded program has a category").toBeDefined();
  const name = category!.name;
  const sections = page.locator("section[aria-labelledby^='library-group-']");
  const filter = page.getByRole("combobox", { name: "Show programs" }).first();

  await page.goto("/library/");
  const row = page.getByRole("region", { name }).getByRole("list");
  await expect(row).toHaveCSS("overflow-x", "auto");

  await page
    .getByRole("button", { name: `Show all programs in ${name}` })
    .click();
  await expect(filter).toHaveText(name);
  await expect(sections).toHaveCount(1);
  await expect(page.getByRole("heading", { name, level: 2 })).toBeFocused();
  const grid = page.getByRole("region", { name }).getByRole("list");
  await expect(grid).not.toHaveCSS("overflow-x", "auto");
  await expect(grid.getByRole("link", { name: program.title })).toBeVisible();
  // Show all is for the overview only.
  await expect(
    page.getByRole("button", { name: /^Show all programs in / }),
  ).toHaveCount(0);

  await filter.click();
  await page.getByRole("option", { name: "All", exact: true }).click();
  await expect(row).toHaveCSS("overflow-x", "auto");
  expect(await sections.count()).toBeGreaterThan(0);
});

test("Articles: each category is a sideways row; Show all lists it as a grid", async ({
  page,
}) => {
  const stamp = Date.now();
  const name = `Long ${stamp}`;
  const total = 6;
  const admin = await newApi(storageStatePath("admin"));
  const category = await postJson<Id>(admin, "/api/articles/categories", {
    name,
  });
  for (let i = 1; i <= total; i++)
    await postJson(admin, "/api/articles/articles", {
      title: `Long read ${i} ${stamp}`,
      category_id: category.id,
      body: "Body",
    });
  await admin.dispose();

  await page.goto("/articles/");
  const section = page.getByRole("region", { name });
  const row = section.getByRole("list");
  await expect(section.getByRole("link")).toHaveCount(total);
  await expect(row).toHaveCSS("overflow-x", "auto");

  await page
    .getByRole("button", { name: `Show all articles in ${name}` })
    .click();
  await expect(page).toHaveURL(new RegExp(`\\?category=${category.id}`));
  await expect(section.getByRole("link")).toHaveCount(total);
  await expect(row).not.toHaveCSS("overflow-x", "auto");
  await expect(page.getByRole("heading", { name, level: 2 })).toBeFocused();
  await expect(
    page.getByRole("button", { name: /^Show all articles in / }),
  ).toHaveCount(0);
});

test.describe("Turkish", () => {
  test.use(localeOptions("tr"));

  // The button's name starts with the words it shows, so a voice-control user
  // who says "Tümünü göster" reaches it (WCAG 2.5.3).
  test("Show all buttons are named from their visible words", async ({
    page,
  }) => {
    const seed = readSeed();
    await page.goto("/library/");
    const library = page.getByRole("button", { name: /^Tümünü göster: / });
    await expect(library.first()).toHaveText("Tümünü göster");

    const categoryName = Object.values(seed.meditationCategories).find(
      (category) => category.id === seed.programs.withCover.categoryId,
    )!.name;
    await expect(
      page.getByRole("button", { name: `Tümünü göster: ${categoryName}` }),
    ).toBeVisible();
  });

  test("Articles: the Show all button's name starts with its visible words", async ({
    page,
  }) => {
    const stamp = Date.now();
    const name = `Kısa ${stamp}`;
    const admin = await newApi(storageStatePath("admin"));
    const category = await postJson<Id>(admin, "/api/articles/categories", {
      name,
    });
    await postJson(admin, "/api/articles/articles", {
      title: `Kısa makale ${stamp}`,
      category_id: category.id,
      body: "Body",
    });
    await admin.dispose();

    await page.goto("/articles/");
    const button = page.getByRole("button", { name: `Tümünü göster: ${name}` });
    await expect(button).toHaveText("Tümünü göster");
  });
});
