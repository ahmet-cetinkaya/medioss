import { describe, expect, test } from "bun:test";
import { getActiveFilterParts } from "./library-filter-description";

describe("getActiveFilterParts", () => {
  test("formats active filters correctly", () => {
    const labels = {
      under10: "Under 10 min",
      to20: "10 to 20 min",
      over20: "Over 20 min",
    };
    const tags = [
      { id: 1, name: "Sleep" },
      { id: 2, name: "Focus" },
    ];

    const parts = getActiveFilterParts("breath", "under10", [1], tags, labels);
    expect(parts).toEqual(["“breath”", "Under 10 min", "Sleep"]);
  });

  test("handles empty filters", () => {
    const labels = {
      under10: "Under 10 min",
      to20: "10 to 20 min",
      over20: "Over 20 min",
    };
    const parts = getActiveFilterParts("", null, [], [], labels);
    expect(parts).toEqual([]);
  });
});
