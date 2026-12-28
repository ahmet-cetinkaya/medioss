import { describe, expect, test } from "bun:test";
import {
  descriptionLength,
  parseProgramId,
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

describe("descriptionLength", () => {
  test("counts code points", () => {
    expect(descriptionLength("a😀")).toBe(2);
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
