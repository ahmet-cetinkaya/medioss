import { describe, expect, test } from "bun:test";
import { getActiveFilterParts } from "./library-filter-description";

describe("getActiveFilterParts", () => {
  test("formats active filters correctly", () => {
    const tags = [
      { id: 1, name: "Sleep" },
      { id: 2, name: "Focus" },
    ];

    const parts = getActiveFilterParts("breath", [1], tags);
    expect(parts).toEqual(["“breath”", "Sleep"]);
  });

  test("handles empty filters", () => {
    const parts = getActiveFilterParts("", [], []);
    expect(parts).toEqual([]);
  });
});
