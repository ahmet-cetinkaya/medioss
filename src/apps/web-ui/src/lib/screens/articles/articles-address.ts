// The Articles list keeps its search, category and favorites view in the
// address (`?q=<text>&category=<id>&favorites=1`), so a reload, back and
// forward restore them.
// The address is user input: both values are checked on the way in.

export const ALL_CATEGORIES = "all";
/** The server rejects a longer search (list articles validator). */
export const SEARCH_MAX_LENGTH = 200;
const QUERY_PARAM = "q";
const CATEGORY_PARAM = "category";
const FAVORITES_PARAM = "favorites";
const FAVORITES_ON = "1";

export type ArticlesFilters = {
  query: string;
  category: string;
  favorites: boolean;
};

/** A trimmed search no longer than the server accepts. */
export function limitSearch(text: string): string {
  return text.trim().slice(0, SEARCH_MAX_LENGTH);
}

/** Reads the filters from a `location.search` string; bad values mean "none". */
export function readFilters(search: string): ArticlesFilters {
  const params = new URLSearchParams(search);
  const category = params.get(CATEGORY_PARAM) ?? "";
  return {
    query: limitSearch(params.get(QUERY_PARAM) ?? ""),
    category: /^[1-9]\d*$/.test(category) ? category : ALL_CATEGORIES,
    favorites: params.get(FAVORITES_PARAM) === FAVORITES_ON,
  };
}

/** The `location.search` string for the filters; "" when none is set. */
export function writeFilters({
  query,
  category,
  favorites,
}: ArticlesFilters): string {
  const params = new URLSearchParams();
  if (query) params.set(QUERY_PARAM, query);
  if (category !== ALL_CATEGORIES) params.set(CATEGORY_PARAM, category);
  if (favorites) params.set(FAVORITES_PARAM, FAVORITES_ON);
  const text = params.toString();
  return text ? `?${text}` : "";
}
