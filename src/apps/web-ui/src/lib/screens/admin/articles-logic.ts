// Admin Articles: pure grouping and filtering of the article list.

import type { ArticleCategory, ArticleSummary } from "$lib/api/articles";

/** `"all"` shows every category; otherwise one category id. */
export type ArticleCategoryFilter = "all" | number;

export type ArticleGroup = {
  category: ArticleCategory;
  articles: ArticleSummary[];
};

/**
 * Articles grouped by category in the server's category order. A category with
 * no articles, or one the filter excludes, gets no group.
 */
export function groupArticles(
  articles: readonly ArticleSummary[],
  categories: readonly ArticleCategory[],
  filter: ArticleCategoryFilter,
): ArticleGroup[] {
  return categories
    .filter((category) => filter === "all" || category.id === filter)
    .map((category) => ({
      category,
      articles: articles.filter((a) => a.category_id === category.id),
    }))
    .filter((group) => group.articles.length > 0);
}
