import { describe, expect, test } from "bun:test";
import { summaryText } from "./summary-text";

describe("summaryText", () => {
  test("prefers the description", () => {
    expect(summaryText({ description: "Why", excerpt: "Start of body" })).toBe(
      "Why",
    );
  });

  test("falls back to the excerpt when the description is empty or blank", () => {
    expect(summaryText({ description: "", excerpt: "Start of body" })).toBe(
      "Start of body",
    );
    expect(summaryText({ description: "  ", excerpt: "Start of body" })).toBe(
      "Start of body",
    );
  });
});
