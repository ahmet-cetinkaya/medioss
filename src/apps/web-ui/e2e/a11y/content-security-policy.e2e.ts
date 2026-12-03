// The Content-Security-Policy header is present on pages and the browser
// blocks scripts the app did not ship (spec 0012: SC-1, SC-2, FR-009).
import { storageStatePath } from "../support/auth";
import { expect, test } from "../support/test-fixture";

const POLICY_HEADER = "content-security-policy";
const PAGES = [
  "/",
  "/library/",
  "/soundscape/",
  "/mood/",
  "/articles/",
  "/about/",
  "/settings/",
];

test.describe("content security policy", () => {
  test.use({ storageState: storageStatePath("member") });

  test("every page response carries a policy that allows no eval and no foreign script", async ({
    request,
  }) => {
    for (const page of PAGES) {
      const response = await request.get(page);
      const policy = response.headers()[POLICY_HEADER];
      expect(policy, page).toBeTruthy();
      const scriptSources = policy
        .split("; ")
        .find((directive) => directive.startsWith("script-src"));
      expect(scriptSources, page).toMatch(/^script-src 'self'/);
      expect(scriptSources, page).not.toContain("unsafe");
      expect(scriptSources, page).not.toContain("https:");
      expect(policy, page).toContain("frame-ancestors 'none'");
    }
  });

  test("an injected inline script, inline handler and foreign script are blocked and reported", async ({
    page,
    cspGuard,
    networkGuard,
  }) => {
    await page.goto("/about/");
    await page.waitForLoadState("networkidle");

    const ran = await page.evaluate(async () => {
      const win = window as unknown as Record<string, boolean>;
      const inline = document.createElement("script");
      inline.textContent = "window.cspInline = true";
      document.body.append(inline);
      const handler = document.createElement("img");
      handler.setAttribute("onerror", "window.cspHandler = true");
      handler.src = "data:image/gif;base64,AAAA";
      document.body.append(handler);
      const foreign = document.createElement("script");
      foreign.src = "https://example.invalid/x.js";
      document.body.append(foreign);
      await new Promise((resolve) => setTimeout(resolve, 500));
      return [win.cspInline, win.cspHandler].filter(Boolean).length;
    });

    expect(ran).toBe(0);
    await expect
      .poll(() => cspGuard.violations.length)
      .toBeGreaterThanOrEqual(2);
    // These violations are the point of the test; keep the fixture from failing it.
    // The foreign script request is deliberate too.
    cspGuard.violations.length = 0;
    networkGuard.requests.length = 0;
  });
});
