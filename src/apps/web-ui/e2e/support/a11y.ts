// axe-core scan limited to WCAG 2.0 A/AA and 2.1 AA; returns serious and critical violations and records every finding.
import AxeBuilder from "@axe-core/playwright";
import { expect, type Page } from "@playwright/test";
import { saveJson } from "./evidence";

export const A11Y_TAGS = ["wcag2a", "wcag2aa", "wcag21aa"];

const GATED_IMPACTS = ["serious", "critical"];

export type A11yViolation = {
  id: string;
  impact: string;
  help: string;
  nodes: string[];
};

export async function scanA11y(
  page: Page,
  evidence: { task: string; name: string },
  configure: (builder: AxeBuilder) => AxeBuilder = (builder) => builder,
): Promise<A11yViolation[]> {
  const results = await configure(
    new AxeBuilder({ page }).withTags(A11Y_TAGS),
  ).analyze();
  const findings = results.violations.map((violation) => ({
    id: violation.id,
    impact: violation.impact ?? "",
    help: violation.help,
    nodes: violation.nodes.map((node) => node.target.join(" ")),
  }));
  // Moderate and minor findings are recorded in the evidence (audit record)
  // but do not fail the scan; only the gated impacts do.
  const violations = findings.filter((finding) =>
    GATED_IMPACTS.includes(finding.impact),
  );
  saveJson(evidence.task, `axe-${evidence.name}`, {
    url: page.url(),
    tags: A11Y_TAGS,
    violations,
    findings,
  });
  return violations;
}

/** Scans the page and fails the test on a critical or serious violation. */
export async function expectNoSeriousViolations(
  page: Page,
  name: string,
): Promise<void> {
  const safeName = name.replace(/[^a-zA-Z0-9._-]+/g, "-");
  const violations = await scanA11y(page, { task: "T25", name: safeName });
  expect(violations, JSON.stringify(violations, null, 2)).toEqual([]);
}
