// Collects Content-Security-Policy violations the browser reports in the
// console, so a blocked script, style or image fails the test (spec 0012 FR-009).
import type { Page } from "@playwright/test";

export type CspGuard = {
  violations: string[];
  /** Throws listing every violation seen so far. */
  assertNone(): void;
};

const VIOLATION_MARKER = "Content Security Policy";

export function guardCsp(page: Page): CspGuard {
  const violations: string[] = [];
  page.on("console", (message) => {
    if (message.text().includes(VIOLATION_MARKER)) {
      violations.push(message.text());
    }
  });
  return {
    violations,
    assertNone() {
      if (violations.length > 0) {
        throw new Error(
          `Content-Security-Policy violations:\n${violations.join("\n")}`,
        );
      }
    },
  };
}
