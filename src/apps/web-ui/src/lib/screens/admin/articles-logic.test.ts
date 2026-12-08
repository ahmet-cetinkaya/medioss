import { describe, expect, test } from "bun:test";
import type { ArticleCategory, ArticleSummary } from "$lib/api/articles";
import { groupArticles } from "./articles-logic";

const categories: ArticleCategory[] = [
  { id: 1, name: "Sleep", article_count: 2 },
  { id: 2, name: "Breathing", article_count: 0 },
  { id: 3, name: "Mindfulness", article_count: 1 },
];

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

const articles = [article(1, 3), article(2, 1), article(3, 1)];

describe("groupArticles", () => {
  test("groups in category order and skips empty categories", () => {
    const groups = groupArticles(articles, categories, "all");
    expect(groups.map((g) => g.category.name)).toEqual([
      "Sleep",
      "Mindfulness",
    ]);
    expect(groups[0].articles.map((a) => a.id)).toEqual([2, 3]);
  });

  test("a category filter keeps only that category", () => {
    const groups = groupArticles(articles, categories, 3);
    expect(groups.map((g) => g.category.id)).toEqual([3]);
  });

  test("a filter on an empty category gives no groups", () => {
    expect(groupArticles(articles, categories, 2)).toEqual([]);
  });
});
