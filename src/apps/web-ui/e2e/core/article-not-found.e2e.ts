// A missing article shows not found with a heading and a way back, like a
// missing program or meditation; Retry would not bring a removed article back.
import { storageStatePath } from "../support/auth";
import { expect, test } from "../support/test-fixture";

test.use({ storageState: storageStatePath("member") });

test("an unknown article id shows not found without Retry", async ({
  page,
}) => {
  await page.goto("/articles/999999/");

  const main = page.getByRole("main");
  await expect(
    main.getByRole("heading", { level: 2, name: "Article not found" }),
  ).toBeVisible();
  await expect(
    main.getByText("This article does not exist or was removed."),
  ).toBeVisible();
  await expect(main.getByRole("button", { name: "Retry" })).toHaveCount(0);
  await main.getByRole("button", { name: "Back to Articles" }).click();
  await expect(page).toHaveURL(/\/articles\/$/);
});
