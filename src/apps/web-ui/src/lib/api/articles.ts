import { request } from "./request";

/** Longest article description, in characters; the server enforces the same. */
export const DESCRIPTION_MAX_LENGTH = 300;

export interface ArticleCategory {
  id: number;
  name: string;
  article_count: number;
}

export interface ArticleMedia {
  id: number;
  kind: "image" | "audio" | "video";
  content_type: string;
  byte_size: number;
}

export interface ArticleSummary {
  id: number;
  title: string;
  /** What the writer says the article is about; empty when none was written. */
  description: string;
  category_id: number;
  cover_media_id: number | null;
  /** The start of the body as plain text, for the list card; may be empty. */
  excerpt: string;
  /** Whether the caller favorited it. */
  favorite: boolean;
  created_at: string;
  updated_at: string;
}

export interface ArticleDetail {
  id: number;
  title: string;
  description: string;
  category_id: number;
  cover_media_id: number | null;
  body: string;
  /** Whether the caller favorited it. */
  favorite: boolean;
  created_at: string;
  updated_at: string;
  media: ArticleMedia[];
  broken_media_ids: number[];
}

export const fetchArticleCategories = () =>
  request<ArticleCategory[]>("/api/articles/categories", undefined, {
    action: "articles.categories.load",
  });

export const createArticlesCategory = (name: string) =>
  request<ArticleCategory>(
    "/api/articles/categories",
    { method: "POST", body: JSON.stringify({ name }) },
    { action: "articles.category.create" },
  );

export const renameArticlesCategory = (id: number, name: string) =>
  request<ArticleCategory>(
    `/api/articles/categories/${id}`,
    { method: "PUT", body: JSON.stringify({ name }) },
    { action: "articles.category.rename" },
  );

export const deleteArticlesCategory = (id: number) =>
  request<void>(
    `/api/articles/categories/${id}`,
    { method: "DELETE" },
    { action: "articles.category.delete" },
  );

export const fetchArticles = (
  categoryId?: number,
  search?: string,
  favoritesOnly = false,
) => {
  const params = new URLSearchParams();
  if (categoryId !== undefined) params.set("category_id", String(categoryId));
  if (search) params.set("search", search);
  if (favoritesOnly) params.set("favorite", "true");
  const query = params.toString();
  const url = query
    ? `/api/articles/articles?${query}`
    : "/api/articles/articles";
  return request<ArticleSummary[]>(url, undefined, {
    action: "articles.load",
  });
};

/** Today's article pick, the same for everyone all day; null with no articles. */
export async function fetchDailyArticle(): Promise<ArticleSummary | null> {
  return (
    (await request<ArticleSummary | undefined>(
      "/api/articles/daily-article",
      undefined,
      { action: "articles.daily.load" },
    )) ?? null
  );
}

export const fetchArticle = (id: number) =>
  request<ArticleDetail>(`/api/articles/articles/${id}`, undefined, {
    action: "article.load",
  });

export const favoriteArticle = (id: number) =>
  request<void>(
    `/api/articles/articles/${id}/favorite`,
    { method: "PUT" },
    { action: "articleFavorite.add" },
  );

export const unfavoriteArticle = (id: number) =>
  request<void>(
    `/api/articles/articles/${id}/favorite`,
    { method: "DELETE" },
    { action: "articleFavorite.remove" },
  );

export interface CreateArticlePayload {
  title: string;
  /** Up to `DESCRIPTION_MAX_LENGTH` characters; empty for none. */
  description?: string;
  category_id: number;
  cover_media_id?: number | null;
  body: string;
}

export const createArticle = (payload: CreateArticlePayload) =>
  request<ArticleDetail>(
    "/api/articles/articles",
    { method: "POST", body: JSON.stringify(payload) },
    { action: "article.create" },
  );

export const updateArticle = (id: number, payload: CreateArticlePayload) =>
  request<ArticleDetail>(
    `/api/articles/articles/${id}`,
    { method: "PUT", body: JSON.stringify(payload) },
    { action: "article.update" },
  );

export const deleteArticle = (id: number) =>
  request<void>(
    `/api/articles/articles/${id}`,
    { method: "DELETE" },
    { action: "article.delete" },
  );

export const articleMediaUrl = (id: number) => `/api/articles/media/${id}`;

/** The cover's URL, or null when the article has none. */
export const coverUrl = (article: { cover_media_id: number | null }) =>
  article.cover_media_id === null
    ? null
    : articleMediaUrl(article.cover_media_id);

export function uploadArticleMedia(
  kind: "image" | "audio" | "video",
  file: File,
) {
  const form = new FormData();
  form.set("kind", kind);
  form.set("file", file);
  return request<ArticleMedia>(
    "/api/articles/media",
    { method: "POST", body: form },
    { action: "article.media.upload" },
  );
}

export const deleteOrphanArticleMedia = (id: number) =>
  request<void>(
    `/api/articles/media/${id}`,
    { method: "DELETE" },
    { action: "article.media.delete" },
  );
