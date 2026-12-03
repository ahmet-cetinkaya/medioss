import { expect, test } from "bun:test";
import { parseArticleId } from "./article-id";

test("reads the id from the reading address", () => {
  expect(parseArticleId("/articles/7/")).toBe(7);
  expect(parseArticleId("/articles/7")).toBe(7);
});

test("the list address and unknown shapes have no id", () => {
  expect(parseArticleId("/articles/")).toBeNull();
  expect(parseArticleId("/articles/abc/")).toBeNull();
  expect(parseArticleId("/articles/7/extra/")).toBeNull();
});
