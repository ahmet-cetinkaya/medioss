import { describe, expect, it } from "bun:test";
import type { ArticleCategory, ArticleSummary } from "../../api/articles";
import { groupArticles, OTHER } from "./articles-groups";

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
