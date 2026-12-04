// Spec 0014 SC-5: the Library filter controls pass the axe scan in English and
// Turkish, reflow at 320 px without sideways scrolling, and are reached by Tab.
import { expectOk, postJson } from "../support/api-client";
import { expectNoSeriousViolations } from "../support/a11y";
import { loginAs, storageStatePath } from "../support/auth";
import { localeOptions } from "../support/locale";
import { readSeed } from "../support/seed-content";
import { expectEveryControlReachedByTab } from "../support/tab-walk";
import { expect, test } from "../support/test-fixture";

const NARROW = { width: 320, height: 800 };
const TAG_NAME = "A11y filter";

for (const locale of ["en", "tr"] as const) {
  test.describe(`library filters (${locale})`, () => {
    test.use({
      ...localeOptions(locale),
      storageState: storageStatePath("member"),
    });

    test("controls are accessible, reflow at 320 px and are reached by Tab", async ({
      page,
    }) => {
      const seed = readSeed();
      const admin = await loginAs("admin");
      const tag = await postJson<{ id: number }>(
        admin,
        "/api/meditation/tags",
        {
          name: TAG_NAME,
        },
      );
      try {
        await expectOk(
          await admin.put(
            `/api/meditation/meditations/${seed.programs.withCover.meditations[0].id}/tags`,
            { data: { tag_ids: [tag.id] } },
          ),
          "tag a meditation",
        );
        await page.setViewportSize(NARROW);

        await page.goto("/library/");
        await expect(
          page.getByRole("checkbox", { name: TAG_NAME }),
        ).toBeVisible();
        await expectNoSeriousViolations(page, `${locale}-library-filters-idle`);
        await expectEveryControlReachedByTab(page, `${locale} library filters`);

        await page.goto(`/library/?len=under10&tag=${tag.id}`);
        await expect(
          page.getByRole("checkbox", { name: TAG_NAME }),
        ).toBeChecked();
        await expectNoSeriousViolations(
          page,
          `${locale}-library-filters-active`,
        );

        await page.goto("/library/?len=over20");
        await expect(page.locator('[data-region-state="empty"]')).toBeVisible();
        await expectNoSeriousViolations(
          page,
          `${locale}-library-filters-empty`,
        );

        const overflow = await page.evaluate(
          () =>
            document.documentElement.scrollWidth -
            document.documentElement.clientWidth,
        );
        expect(
          overflow,
          "no sideways page scroll at 320 px",
        ).toBeLessThanOrEqual(0);
      } finally {
        await expectOk(
          await admin.delete(`/api/meditation/tags/${tag.id}`),
          "delete the tag",
        );
        await admin.dispose();
      }
    });
  });
}
