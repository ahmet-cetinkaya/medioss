import { describe, expect, it } from "bun:test";
import type { ArticleCategory, ArticleSummary } from "../../api/articles";
import {
  groupArticles,
  OTHER,
  PREVIEW_LIMIT,
  previewGroup,
} from "./articles-groups";

const category = (id: number, name: string): ArticleCategory => ({
  id,
  name,
  article_count: 0,
});
const article = (id: number, categoryId: number): ArticleSummary => ({
  id,
  title: `Article ${id}`,
  category_id: categoryId,
  cover_media_id: null,
  excerpt: "",
  favorite: false,
  created_at: "2026-01-01T00:00:00Z",
  updated_at: "2026-01-01T00:00:00Z",
});

describe("groupArticles", () => {
  it("groups by category in the category order and keeps the article order", () => {
    const groups = groupArticles(
      [article(1, 2), article(2, 1), article(3, 2)],
      [category(1, "Calm"), category(2, "Focus")],
    );
    expect(groups.map((group) => group.key)).toEqual([
      "category-1",
      "category-2",
    ]);
    expect(groups[1].articles.map((a) => a.id)).toEqual([1, 3]);
  });

  it("leaves out a category with no article", () => {
    const groups = groupArticles(
      [article(1, 1)],
      [category(1, "Calm"), category(2, "Focus")],
    );
    expect(groups).toHaveLength(1);
  });

  it("lists an article whose category is not loaded under other", () => {
    const groups = groupArticles([article(1, 9)], [category(1, "Calm")]);
    expect(groups).toHaveLength(1);
    expect(groups[0].key).toBe(OTHER);
    expect(groups[0].category).toBeNull();
  });

  it("returns no group for no article", () => {
    expect(groupArticles([], [category(1, "Calm")])).toEqual([]);
  });
});

describe("previewGroup", () => {
  const many = Array.from({ length: PREVIEW_LIMIT + 2 }, (_, i) =>
    article(i + 1, 1),
  );
  const [group] = groupArticles(many, [category(1, "Calm")]);

  it("shows the newest few and reports more in the overview", () => {
    const shown = previewGroup(group, true);
    expect(shown.articles.map((a) => a.id)).toEqual(
      many.slice(0, PREVIEW_LIMIT).map((a) => a.id),
    );
    expect(shown.more).toBe(true);
  });

  it("shows everything outside the overview", () => {
    const shown = previewGroup(group, false);
    expect(shown.articles).toHaveLength(many.length);
    expect(shown.more).toBe(false);
  });

  it("shows a short category whole, with no Show all", () => {
    const [short] = groupArticles(many.slice(0, PREVIEW_LIMIT), [
      category(1, "Calm"),
    ]);
    expect(previewGroup(short, true).more).toBe(false);
    expect(previewGroup(short, true).articles).toHaveLength(PREVIEW_LIMIT);
  });

  it("never cuts articles whose category did not load", () => {
    const [orphans] = groupArticles(many, []);
    expect(orphans.key).toBe(OTHER);
    expect(previewGroup(orphans, true).articles).toHaveLength(many.length);
    expect(previewGroup(orphans, true).more).toBe(false);
  });
});
