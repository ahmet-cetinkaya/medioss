import { expect, test } from "bun:test";
import { embedMarkdown, insertEmbed } from "./insert-embed";

const EMBED = embedMarkdown(7);

test("embed syntax uses the media scheme", () => {
  expect(EMBED).toBe("![](media://7)");
});

test("inserts into an empty body without padding", () => {
  expect(insertEmbed("", null, EMBED)).toBe(EMBED);
});

test("appends on its own paragraph when the caret is unknown", () => {
  expect(insertEmbed("Hello", null, EMBED)).toBe(`Hello\n\n${EMBED}`);
});

test("splits text at the caret into separate paragraphs", () => {
  expect(insertEmbed("AB", 1, EMBED)).toBe(`A\n\n${EMBED}\n\nB`);
});

test("clamps an out-of-range caret", () => {
  expect(insertEmbed("AB", 99, EMBED)).toBe(`AB\n\n${EMBED}`);
  expect(insertEmbed("AB", -3, EMBED)).toBe(`${EMBED}\n\nAB`);
});
