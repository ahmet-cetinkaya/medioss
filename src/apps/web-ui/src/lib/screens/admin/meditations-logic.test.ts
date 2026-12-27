import { describe, expect, test } from "bun:test";
import {
  descriptionLength,
  foldForSearch,
  meditationMatchesSearch,
  parseProgramId,
  swapped,
  normalizeTagName,
  validateTagName,
  canSelectMoreTags,
} from "./meditations-logic";

describe("parseProgramId", () => {
  test("reads the program from the address", () => {
    expect(parseProgramId("/admin/meditations/")).toBeNull();
    expect(parseProgramId("/admin/meditations/12/")).toBe(12);
    expect(parseProgramId("/admin/meditations/12")).toBe(12);
    expect(parseProgramId("/admin/meditations/x/")).toBeNull();
  });
});

describe("swapped", () => {
  test("returns a swapped copy and leaves the input alone", () => {
    const input = [1, 2, 3];
    expect(swapped(input, 0, 1)).toEqual([2, 1, 3]);
    expect(input).toEqual([1, 2, 3]);
  });
});

describe("descriptionLength", () => {
  test("counts code points", () => {
    expect(descriptionLength("a😀")).toBe(2);
  });
});

describe("foldForSearch", () => {
  test("ignores case, diacritics and Turkish dotless i", () => {
    expect(foldForSearch("AKŞAM")).toBe("aksam");
    expect(foldForSearch("Işık")).toBe("isik");
    expect(foldForSearch("İç Huzur")).toBe("ic huzur");
  });
});

describe("meditationMatchesSearch", () => {
  const meditation = {
    name: "Derin Nefes",
    programs: [{ id: 1, title: "Sabah Rutini" }],
  };

  test("a blank search matches everything", () => {
    expect(meditationMatchesSearch(meditation, "  ")).toBe(true);
  });

  test("matches the meditation name", () => {
    expect(meditationMatchesSearch(meditation, "nefes")).toBe(true);
  });

  test("matches any program title", () => {
    expect(meditationMatchesSearch(meditation, "SABAH")).toBe(true);
  });

  test("does not match unrelated text", () => {
    expect(meditationMatchesSearch(meditation, "uyku")).toBe(false);
  });

  test("a meditation without programs matches by name only", () => {
    expect(meditationMatchesSearch({ name: "Odak" }, "odak")).toBe(true);
    expect(meditationMatchesSearch({ name: "Odak" }, "sabah")).toBe(false);
  });
});

describe("normalizeTagName", () => {
  test("trims and collapses whitespace", () => {
    expect(normalizeTagName("  Sleep   Deep  ")).toBe("Sleep Deep");
    expect(normalizeTagName("Sleep")).toBe("Sleep");
  });
});

describe("validateTagName", () => {
  test("validates length and control characters", () => {
    expect(validateTagName("Sleep")).toBe(true);
    expect(validateTagName("")).toBe(false);
    expect(validateTagName("a".repeat(41))).toBe(false);
    expect(validateTagName("a\u0000b")).toBe(false);
  });
});

describe("canSelectMoreTags", () => {
  test("enforces 10 tag cap", () => {
    expect(canSelectMoreTags(9)).toBe(true);
    expect(canSelectMoreTags(10)).toBe(false);
    expect(canSelectMoreTags(11)).toBe(false);
  });
});
