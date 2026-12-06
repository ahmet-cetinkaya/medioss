// On a phone the four Admin section chips sit in two even rows, so no chip
// is left alone on a second row.
import { storageStatePath } from "../support/auth";
import { expect, test } from "../support/test-fixture";

const PHONE = { width: 390, height: 844 };
const CHIPS_PER_ROW = 2;

test.use({ storageState: storageStatePath("admin") });

test("admin section chips form two rows of two on a phone", async ({
  page,
}) => {
  await page.setViewportSize(PHONE);
  await page.goto("/admin/");
  const chips = page
    .getByRole("group", { name: "Admin section" })
    .locator("label");
  await expect(chips).toHaveCount(4);

  const tops = await chips.evaluateAll((labels) =>
    labels.map((label) => Math.round(label.getBoundingClientRect().top)),
  );
  const chipsPerTop = [...new Set(tops)].map(
    (top) => tops.filter((other) => other === top).length,
  );
  expect(chipsPerTop).toEqual([CHIPS_PER_ROW, CHIPS_PER_ROW]);
});
