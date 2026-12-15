// The Articles list grouped by category, in the server's category order (by
// name). A category with no article gets no group, so no empty heading shows.
// Articles keep the order they arrive in (newest first) inside a group.

import type { ArticleCategory, ArticleSummary } from "../../api/articles";

export type ArticleGroup = {
  /** Heading id part: `category-<id>`, or `other` for a category not in the list. */
  key: string;
  /** `null` for articles whose category is not in the loaded list. */
  category: ArticleCategory | null;
  articles: ArticleSummary[];
};

export const OTHER = "other";

export function groupArticles(
  articles: readonly ArticleSummary[],
  categories: readonly ArticleCategory[],
): ArticleGroup[] {
  const known = new Set(categories.map((category) => category.id));
  const groups: ArticleGroup[] = categories
    .map((category) => ({
      key: `category-${category.id}`,
      category,
      articles: articles.filter(
        (article) => article.category_id === category.id,
      ),
    }))
    .filter((group) => group.articles.length > 0);
  // Never drop an article: one whose category did not load is still listed.
  const rest = articles.filter((article) => !known.has(article.category_id));
  if (rest.length > 0)
    groups.push({ key: OTHER, category: null, articles: rest });
  return groups;
}
