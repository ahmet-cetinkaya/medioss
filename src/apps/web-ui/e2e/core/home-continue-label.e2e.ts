// The Continue card's link name must contain the title the card shows, so a
// voice-control user who says what they see reaches it (WCAG 2.5.3).
import { storageStatePath } from "../support/auth";
import { expect, test } from "../support/test-fixture";

test.use({ storageState: storageStatePath("member") });

test("the continue link's name starts with Continue and contains the visible title", async ({
  page,
}) => {
  await page.goto("/");
  const link = page.getByRole("link", { name: /^Continue / });
  await expect(link).toBeVisible();

  const title = (await link.getByRole("heading").innerText()).trim();
  const name = await link.getAttribute("aria-label");
  expect(title).not.toBe("");
  expect(name).toContain(`Continue ${title}`);
});
