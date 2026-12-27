import { describe, expect, test } from "bun:test";
import {
  emptyAddress,
  hasFilters,
  readAddress,
  writeAddress,
} from "./library-address";

describe("readAddress", () => {
  test("reads the search and repeated tags", () => {
    expect(readAddress("?q=calm&tag=3&tag=5")).toEqual({
      query: "calm",
      tagIds: [3, 5],
      show: "all",
    });
  });

  test("drops junk tags and repeats, and caps the tags", () => {
    expect(readAddress("?tag=abc&tag=-2&tag=0&tag=7&tag=7")).toEqual({
      query: "",
      tagIds: [7],
      show: "all",
    });
    const many = Array.from({ length: 14 }, (_, i) => `tag=${i + 1}`).join("&");
    expect(readAddress(`?${many}`).tagIds).toHaveLength(10);
  });

  test("an empty address has no filter", () => {
    expect(hasFilters(readAddress(""))).toBe(false);
    expect(readAddress("")).toEqual(emptyAddress());
  });
});

describe("the dropdown choice", () => {
  test("survives a round trip", () => {
    for (const show of ["completed", "favorites", "category-4"] as const) {
      const url = new URL("https://example.test/library/");
      writeAddress(url, { ...emptyAddress(), show });
      expect(readAddress(url.search).show).toBe(show);
    }
  });

  test("is All when it cannot be read", () => {
    expect(readAddress("?show=category-x").show).toBe("all");
    expect(readAddress("?show=newest").show).toBe("all");
  });
});

describe("writeAddress", () => {
  test("round-trips and keeps unrelated parameters", () => {
    const url = new URL("https://example.test/library/?id=9&q=old");
    writeAddress(url, { query: "calm", tagIds: [2, 4], show: "all" });
    expect(url.search).toBe("?id=9&q=calm&tag=2&tag=4");
    expect(readAddress(url.search)).toEqual({
      query: "calm",
      tagIds: [2, 4],
      show: "all",
    });
  });

  test("clearing removes only the filter parameters", () => {
    const url = new URL("https://example.test/library/?id=9&tag=2");
    writeAddress(url, emptyAddress());
    expect(url.search).toBe("?id=9");
  });
});
