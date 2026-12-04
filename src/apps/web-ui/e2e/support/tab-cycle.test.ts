import { describe, expect, test } from "bun:test";
import { tabWalkProblem } from "./tab-cycle";

const expected = ["A:one", "BUTTON:two", "A:three"];

describe("tabWalkProblem", () => {
  test("a walk that wraps to the start after every control is healthy", () => {
    const stops = ["A:one", "BUTTON:two", "A:three", "A:one"];
    expect(tabWalkProblem(stops, expected)).toBeNull();
  });

  test("a walk that leaves the page after every control is healthy", () => {
    const stops = ["A:one", "BUTTON:two", "A:three", null];
    expect(tabWalkProblem(stops, expected)).toBeNull();
  });

  test("a cycle that wraps early and skips a control is reported", () => {
    const stops = ["A:one", "BUTTON:two", "A:one"];
    expect(tabWalkProblem(stops, expected)).toContain("A:three");
  });

  test("a loop that never leaves the page or returns to its start is a trap", () => {
    const stops = ["A:one", "BUTTON:two", "A:three", "BUTTON:two", "A:three"];
    expect(tabWalkProblem(stops, expected)).toContain("trap");
  });
});
