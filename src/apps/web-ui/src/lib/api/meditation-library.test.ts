import { describe, expect, test } from "bun:test";
import { libraryUrl } from "./meditation-library";

describe("libraryUrl", () => {
  test("keeps the plain address when no filter is set", () => {
    expect(libraryUrl()).toBe("/api/meditation/library");
    expect(libraryUrl({ query: "  ", tagIds: [] })).toBe(
      "/api/meditation/library",
    );
  });

  test("adds the search, the band and the tags", () => {
    expect(libraryUrl({ query: "sleep", tagIds: [3, 5] })).toBe(
      "/api/meditation/library?q=sleep&tag=3%2C5",
    );
  });

  test("limits the list by program membership", () => {
    expect(libraryUrl({ unassigned: true })).toBe(
      "/api/meditation/library?unassigned=true",
    );
    expect(libraryUrl({ query: "calm", notInProgram: 4 })).toBe(
      "/api/meditation/library?q=calm&not_in_program=4",
    );
  });
});
