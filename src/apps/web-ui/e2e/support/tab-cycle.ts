/** What a Tab walk saw: a control name per press, or null once focus left the page. */
export type TabStop = string | null;

/**
 * Judges one Tab walk. A healthy walk either leaves the page (null) or wraps
 * back to the first control, and by then it has focused every expected control.
 * Anything else is a trap: focus loops among some controls and never ends.
 * Returns a message for the first problem, or null when the walk is healthy.
 */
export function tabWalkProblem(
  stops: TabStop[],
  expected: string[],
): string | null {
  const seen = new Set<string>();
  const first = stops[0] ?? null;
  let ended = false;
  for (const [index, stop] of stops.entries()) {
    if (stop === null || (index > 0 && stop === first)) {
      ended = true;
      break;
    }
    seen.add(stop);
  }
  if (!ended) return "focus never left the page or wrapped to its start (trap)";
  const missing = expected.filter((name) => !seen.has(name));
  return missing.length === 0
    ? null
    : `controls never focused by Tab: ${missing.join(", ")}`;
}
