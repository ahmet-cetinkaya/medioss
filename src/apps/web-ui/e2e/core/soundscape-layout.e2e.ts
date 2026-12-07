// The Saved mixes column is wide enough for its heading on one line, also in
// Turkish ("Kayıtlı karışımlar"), the longer of the two.
import { storageStatePath } from "../support/auth";
import { localeOptions } from "../support/locale";
import { expect, test } from "../support/test-fixture";

// One `heading` line is 26 px; a wrapped heading doubles that.
const SINGLE_LINE_HEADING_MAX_PX = 40;

test.use({ storageState: storageStatePath("member"), ...localeOptions("tr") });

test("the Saved mixes heading stays on one line on desktop", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/soundscape/");
  const heading = page.getByRole("heading", {
    name: "Kayıtlı karışımlar",
    exact: true,
  });
  await expect(heading).toBeVisible();
  const box = await heading.boundingBox();
  expect(box?.height).toBeLessThan(SINGLE_LINE_HEADING_MAX_PX);
});
