// Perf measures (spec 0013): one named number per procedure, collected into
// .agents/qa/perf/results.json. Targets are the spec's SC numbers.
import fs from "node:fs";
import path from "node:path";
import { qaDir } from "./server-env";

export const RUNS_PER_MEASURE = 5;
export const MIN_API_CALLS = 200;

export type Measure = {
  name: string;
  value: number;
  unit: "ms" | "KB" | "MB" | "count";
  target: number;
  met: boolean;
};

/** Link used for cold loads: 10 Mbit/s down and up, 40 ms round trip. */
export const COLD_LINK = {
  offline: false,
  latency: 40,
  downloadThroughput: (10 * 1000 * 1000) / 8,
  uploadThroughput: (10 * 1000 * 1000) / 8,
} as const;

export const median = (values: number[]): number => {
  const sorted = [...values].sort((a, b) => a - b);
  const middle = Math.floor(sorted.length / 2);
  return sorted.length % 2
    ? sorted[middle]
    : (sorted[middle - 1] + sorted[middle]) / 2;
};

export const percentile = (values: number[], fraction: number): number => {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[
    Math.min(sorted.length - 1, Math.ceil(fraction * sorted.length) - 1)
  ];
};

const resultsFile = (): string =>
  path.join(qaDir, "perf", `results-${process.env.E2E_PORT ?? "3000"}.json`);

/** Adds (or replaces) one measure; the file is shared by every perf test. */
export function recordMeasure(
  name: string,
  value: number,
  unit: Measure["unit"],
  target: number,
): Measure {
  const file = resultsFile();
  fs.mkdirSync(path.dirname(file), { recursive: true });
  const all: Measure[] = fs.existsSync(file)
    ? JSON.parse(fs.readFileSync(file, "utf8"))
    : [];
  const measure = {
    name,
    value: Math.round(value * 100) / 100,
    unit,
    target,
    met: value <= target,
  };
  fs.writeFileSync(
    file,
    JSON.stringify([...all.filter((m) => m.name !== name), measure], null, 2),
  );
  return measure;
}

/** Starts a clean results file; the reference-data test calls it first. */
export function resetMeasures(): void {
  fs.rmSync(resultsFile(), { force: true });
}
