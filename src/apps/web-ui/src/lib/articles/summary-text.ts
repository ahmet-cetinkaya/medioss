import type { ArticleSummary } from "../api/articles";

/**
 * The line shown under an article's title: the writer's description, or the
 * start of the body for an article that has none.
 */
export function summaryText(
  article: Pick<ArticleSummary, "description" | "excerpt">,
): string {
  return article.description.trim() || article.excerpt;
}
