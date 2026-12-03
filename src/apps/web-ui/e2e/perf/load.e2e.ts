// Spec 0013 load measures: cold transfer size (SC-1), cold time to interactive
// on the simulated link (SC-2), first content unthrottled (SC-3) and the warm
// reload that must not fetch /_astro/ files again (FR-003).
import type {
  Browser,
  BrowserContext,
  CDPSession,
  Page,
} from "@playwright/test";
import { storageStatePath } from "../support/auth";
import {
  COLD_LINK,
  median,
  recordMeasure,
  RUNS_PER_MEASURE,
} from "../support/perf";
import { expect, test } from "../support/test-fixture";

test.setTimeout(30 * 60_000);

const KB = 1024;
const SIGNED_OUT = { cookies: [], origins: [] };
const SCREENS: {
  name: string;
  path: string;
  interactiveMs: number;
  firstContentMs: number;
}[] = [
  { name: "home", path: "/", interactiveMs: 2500, firstContentMs: 1500 },
  {
    name: "library",
    path: "/library/",
    interactiveMs: 3000,
    firstContentMs: 1500,
  },
  {
    name: "soundscape",
    path: "/soundscape/",
    interactiveMs: 3000,
    firstContentMs: 1500,
  },
  { name: "mood", path: "/mood/", interactiveMs: 3000, firstContentMs: 1000 },
  {
    name: "history",
    path: "/history/",
    interactiveMs: 3000,
    firstContentMs: 1000,
  },
  { name: "stats", path: "/stats/", interactiveMs: 3000, firstContentMs: 1000 },
  {
    name: "articles",
    path: "/articles/",
    interactiveMs: 3000,
    firstContentMs: 1500,
  },
];
const HOME_TRANSFER_TARGET_KB = 350;
const LARGEST_JS_TARGET_KB = 150;

type Transfer = { url: string; bytes: number };

/** Records every response's transferred bytes (compressed on the wire). */
async function watchTransfer(
  context: BrowserContext,
  page: Page,
  link?: typeof COLD_LINK,
) {
  const client: CDPSession = await context.newCDPSession(page);
  await client.send("Network.enable");
  await client.send("Network.setCacheDisabled", { cacheDisabled: false });
  if (link) await client.send("Network.emulateNetworkConditions", link);
  const urls = new Map<string, string>();
  const transfers: Transfer[] = [];
  client.on("Network.requestWillBeSent", (event) =>
    urls.set(event.requestId, event.request.url),
  );
  client.on("Network.loadingFinished", (event) =>
    transfers.push({
      url: urls.get(event.requestId) ?? "",
      bytes: event.encodedDataLength,
    }),
  );
  return { client, transfers };
}

const isStatic = (url: string): boolean => {
  const { pathname } = new URL(url);
  return (
    !pathname.startsWith("/api/") &&
    !/\/(audio|download|media)\b/.test(pathname)
  );
};

/** The moment the main region has content and a Tab press lands on a control. */
async function waitInteractive(page: Page): Promise<void> {
  await expect(page.locator('[data-region-state="loading"]')).toHaveCount(0);
  await expect
    .poll(async () => {
      await page.keyboard.press("Tab");
      return page.evaluate(() => document.activeElement !== document.body);
    })
    .toBe(true);
}

async function coldLoad(
  browser: Browser,
  path: string,
  storageState: string | typeof SIGNED_OUT,
) {
  const context = await browser.newContext({ storageState });
  const page = await context.newPage();
  const { transfers } = await watchTransfer(context, page, COLD_LINK);
  const started = Date.now();
  await page.goto(path, { waitUntil: "commit" });
  // Signed out, Home redirects to the login page, so there is no region to wait for.
  if (storageState === SIGNED_OUT) await page.waitForLoadState("networkidle");
  else await waitInteractive(page);
  const interactive = Date.now() - started;
  await page.waitForLoadState("networkidle");
  await context.close();
  return { interactive, transfers: transfers.filter((t) => isStatic(t.url)) };
}

test("cold transfer size of Home, signed in and signed out (SC-1)", async ({
  browser,
}) => {
  for (const [label, state] of [
    ["signed-in", storageStatePath("member")],
    ["signed-out", SIGNED_OUT],
  ] as const) {
    const run = await coldLoad(browser, "/", state);
    const total = run.transfers.reduce((sum, t) => sum + t.bytes, 0) / KB;
    const largestJs =
      Math.max(
        0,
        ...run.transfers
          .filter((t) => t.url.endsWith(".js"))
          .map((t) => t.bytes),
      ) / KB;
    recordMeasure(
      `home-transfer-${label}`,
      total,
      "KB",
      HOME_TRANSFER_TARGET_KB,
    );
    recordMeasure(
      `home-largest-js-${label}`,
      largestJs,
      "KB",
      LARGEST_JS_TARGET_KB,
    );
  }
});

for (const screen of SCREENS) {
  test(`cold interactive time of ${screen.name} on the simulated link (SC-2)`, async ({
    browser,
  }) => {
    const times: number[] = [];
    for (let run = 0; run < RUNS_PER_MEASURE; run += 1) {
      times.push(
        (await coldLoad(browser, screen.path, storageStatePath("member")))
          .interactive,
      );
    }
    recordMeasure(
      `interactive-${screen.name}`,
      median(times),
      "ms",
      screen.interactiveMs,
    );
  });

  test(`first content of ${screen.name} on the reference data (SC-3)`, async ({
    browser,
  }) => {
    const times: number[] = [];
    for (let run = 0; run < RUNS_PER_MEASURE; run += 1) {
      const context = await browser.newContext({
        storageState: storageStatePath("member"),
      });
      const page = await context.newPage();
      const started = Date.now();
      await page.goto(screen.path, { waitUntil: "commit" });
      await page
        .locator('[data-region-state]:not([data-region-state="loading"])')
        .first()
        .waitFor();
      times.push(Date.now() - started);
      await context.close();
    }
    recordMeasure(
      `first-content-${screen.name}`,
      median(times),
      "ms",
      screen.firstContentMs,
    );
  });
}

test("a warm reload downloads no /_astro/ file again (FR-003)", async ({
  browser,
}) => {
  const context = await browser.newContext({
    storageState: storageStatePath("member"),
  });
  const page = await context.newPage();
  const { transfers } = await watchTransfer(context, page);
  await page.goto("/");
  await waitInteractive(page);
  await page.waitForLoadState("networkidle");
  transfers.length = 0;
  await page.reload();
  await waitInteractive(page);
  await page.waitForLoadState("networkidle");
  const downloaded = transfers.filter(
    (t) => t.url.includes("/_astro/") && t.bytes > 0,
  ).length;
  recordMeasure("warm-astro-downloads", downloaded, "count", 0);
  await context.close();
});
