import { describe, expect, test } from "bun:test";
import {
  ALL_CATEGORIES,
  SEARCH_MAX_LENGTH,
  limitSearch,
  readFilters,
  writeFilters,
} from "./articles-address";

describe("articles address", () => {
  test("reads the search and the category", () => {
    expect(readFilters("?q=calm&category=3")).toEqual({
      query: "calm",
      category: "3",
      favorites: false,
    });
  });

  test("reads the favorites view; anything but 1 means off", () => {
    expect(readFilters("?favorites=1").favorites).toBe(true);
    for (const other of ["", "0", "true", "yes"]) {
      expect(readFilters(`?favorites=${other}`).favorites).toBe(false);
    }
  });

  test("an empty or bad address means no filter", () => {
    expect(readFilters("")).toEqual({
      query: "",
      category: ALL_CATEGORIES,
      favorites: false,
    });
    for (const bad of ["abc", "0", "-2", "1.5", "3x", ""]) {
      expect(readFilters(`?category=${bad}`).category).toBe(ALL_CATEGORIES);
    }
  });

  test("cuts an over-long search to the server limit", () => {
    const long = "a".repeat(SEARCH_MAX_LENGTH + 50);
    expect(readFilters(`?q=${long}`).query).toHaveLength(SEARCH_MAX_LENGTH);
    expect(limitSearch(`  ${long}  `)).toHaveLength(SEARCH_MAX_LENGTH);
  });

  test("writes only the filters that are set", () => {
    expect(
      writeFilters({ query: "", category: ALL_CATEGORIES, favorites: false }),
    ).toBe("");
    expect(
      writeFilters({ query: "a b", category: "2", favorites: false }),
    ).toBe("?q=a+b&category=2");
    expect(writeFilters({ query: "", category: "2", favorites: false })).toBe(
      "?category=2",
    );
    expect(
      writeFilters({ query: "", category: ALL_CATEGORIES, favorites: true }),
    ).toBe("?favorites=1");
  });
});
