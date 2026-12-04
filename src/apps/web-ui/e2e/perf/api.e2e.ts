// Spec 0013 SC-4: server time per API call, 95th percentile over at least 200
// calls. The time comes from the Server-Timing header, which the server sends
// only when MEDIOSS_PERF_TIMING=1 (`make perf` sets it).
import { newApi } from "../support/api-client";
import { storageStatePath } from "../support/auth";
import { MIN_API_CALLS, percentile, recordMeasure } from "../support/perf";
import { expect, test } from "../support/test-fixture";

test.setTimeout(15 * 60_000);

const P95 = 0.95;
const LIST_TARGET_MS = 100;
const STATISTICS_TARGET_MS = 200;
const RANGE = "range=all&tz_offset_minutes=0";

const ENDPOINTS: { url: string; targetMs: number; label?: string }[] = [
  { url: "/api/meditation/library", targetMs: LIST_TARGET_MS },
  // Spec 0014 SC-9: a filtered Library and the offered tags stay on target.
  {
    url: "/api/meditation/library?duration=10to20&tag=1",
    targetMs: LIST_TARGET_MS,
    label: "meditation/library-filtered",
  },
  {
    url: "/api/meditation/library/tags",
    targetMs: LIST_TARGET_MS,
    label: "meditation/library-tags",
  },
  { url: "/api/meditation/recent-programs", targetMs: LIST_TARGET_MS },
  { url: "/api/meditation/continue", targetMs: LIST_TARGET_MS },
  { url: "/api/meditation/daily-suggestion", targetMs: LIST_TARGET_MS },
  { url: "/api/meditation/favorites", targetMs: LIST_TARGET_MS },
  { url: `/api/timeline?${RANGE}`, targetMs: LIST_TARGET_MS },
  { url: "/api/articles/articles", targetMs: LIST_TARGET_MS },
  { url: "/api/articles/categories", targetMs: LIST_TARGET_MS },
  { url: "/api/soundscape/sounds", targetMs: LIST_TARGET_MS },
  { url: "/api/soundscape/mixes", targetMs: LIST_TARGET_MS },
  { url: `/api/mood?${RANGE}`, targetMs: STATISTICS_TARGET_MS },
  { url: `/api/mood/statistics?${RANGE}`, targetMs: STATISTICS_TARGET_MS },
  {
    url: `/api/meditation/statistics?${RANGE}`,
    targetMs: STATISTICS_TARGET_MS,
  },
];

const SERVER_TIME = /app;dur=([\d.]+)/;

for (const { url, targetMs, label } of ENDPOINTS) {
  test(`server time of ${label ?? url.split("?")[0]} (SC-4)`, async () => {
    const api = await newApi(storageStatePath("member"));
    const server: number[] = [];
    const client: number[] = [];
    for (let call = 0; call < MIN_API_CALLS; call += 1) {
      const started = performance.now();
      const response = await api.get(url);
      client.push(performance.now() - started);
      expect(response.ok(), `${url} status`).toBe(true);
      const header = response.headers()["server-timing"];
      expect(
        header,
        "Server-Timing missing: run with MEDIOSS_PERF_TIMING=1",
      ).toBeTruthy();
      server.push(Number(SERVER_TIME.exec(header)?.[1]));
    }
    const name = `api-${label ?? url.split("?")[0].replace("/api/", "")}`;
    recordMeasure(`${name}-p95`, percentile(server, P95), "ms", targetMs);
    recordMeasure(
      `${name}-client-p95`,
      percentile(client, P95),
      "ms",
      targetMs,
    );
    await api.dispose();
  });
}
