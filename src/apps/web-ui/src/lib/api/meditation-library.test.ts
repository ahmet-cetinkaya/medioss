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
});
