// Spec 0013 SC-7: time from process start to a healthy /api/health, and the
// resident plus swapped memory (VmRSS + VmSwap) after one minute idle. This test starts its own copy of the
// release binary on a copy of the seeded data dir, so the shared server is not
// restarted.
import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { recordMeasure } from "../support/perf";
import {
  builtinSoundsDir,
  e2eDataDir,
  qaDir,
  repoRoot,
  sessionSecret,
} from "../support/server-env";
import { expect, test } from "../support/test-fixture";

test.setTimeout(5 * 60_000);

const STARTUP_TARGET_MS = 3000;
const MEMORY_TARGET_MB = 150;
const IDLE_MS = 60_000;
const POLL_MS = 20;
const KB_PER_MB = 1024;
const PORT = 3999;
const GIVE_UP_FACTOR = 10;

/** Resident plus swapped-out memory, so a process cannot look small by being swapped. */
function residentAndSwappedKb(pid: number | undefined): number {
  const status = fs.readFileSync(`/proc/${pid}/status`, "utf8");
  const field = (name: string) =>
    Number(new RegExp(`^${name}:\\s+(\\d+) kB`, "m").exec(status)?.[1] ?? 0);
  return field("VmRSS") + field("VmSwap");
}

async function healthy(): Promise<boolean> {
  try {
    return (await fetch(`http://127.0.0.1:${PORT}/api/health`)).ok;
  } catch {
    return false;
  }
}

test("startup time and idle memory (SC-7)", async () => {
  const copy = path.join(qaDir, "perf", `startup-data-${Date.now()}`);
  fs.cpSync(e2eDataDir(), copy, { recursive: true });
  const staticDir = path.join(
    qaDir,
    `static-${process.env.E2E_PORT ?? "3000"}`,
  );
  const binary = path.join(repoRoot, "target", "release", "medioss");

  const started = Date.now();
  const server = spawn(binary, [], {
    stdio: "ignore",
    env: {
      ...process.env,
      MEDIOSS_DATA_DIR: copy,
      MEDIOSS_STATIC_DIR: staticDir,
      MEDIOSS_ORIGIN: `http://127.0.0.1:${PORT}`,
      MEDIOSS_BUILTIN_SOUNDS_DIR: builtinSoundsDir,
      SESSION_COOKIE_SECURE: "false",
      SESSION_SECRET: sessionSecret(),
      PORT: String(PORT),
    },
  });
  try {
    while (!(await healthy())) {
      if (Date.now() - started > STARTUP_TARGET_MS * GIVE_UP_FACTOR) {
        throw new Error("the server did not become healthy");
      }
      await new Promise((resolve) => setTimeout(resolve, POLL_MS));
    }
    recordMeasure(
      "startup-to-healthy",
      Date.now() - started,
      "ms",
      STARTUP_TARGET_MS,
    );
    await new Promise((resolve) => setTimeout(resolve, IDLE_MS));
    expect(server.exitCode, "the server is still running").toBeNull();
    const memoryKb = residentAndSwappedKb(server.pid);
    expect(memoryKb).toBeGreaterThan(0);
    recordMeasure("idle-memory", memoryKb / KB_PER_MB, "MB", MEMORY_TARGET_MB);
  } finally {
    server.kill("SIGTERM");
  }
});
