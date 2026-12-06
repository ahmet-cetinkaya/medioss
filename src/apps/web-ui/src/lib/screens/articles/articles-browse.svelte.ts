// What the Articles screen shows, shared by the header search, the header
// category dropdown and the content: the open article (from the path), the
// search (`?q=`, like the Library) and the chosen category. No browser access
// at module top level: consumers call `connect()` from `onMount`; it reads the
// address and follows back/forward (`popstate`).

import { parseArticleId } from "./article-id";

export const ALL_CATEGORIES = "all";
const QUERY_PARAM = "q";
const LIST_PATH = "/articles/";

class ArticlesBrowse {
  #articleId = $state<number | null>(null);
  #query = $state("");
  #connections = 0;

  /** Chosen category id as a string, or `ALL_CATEGORIES`. */
  category = $state<string>(ALL_CATEGORIES);

  /** The open article's id, or null for the list. */
  get articleId(): number | null {
    return this.#articleId;
  }

  /** The active search, trimmed; "" means none. */
  get query(): string {
    return this.#query;
  }

  /** Whether a search or a category narrows the list. */
  get filtered(): boolean {
    return this.#query !== "" || this.category !== ALL_CATEGORIES;
  }

  #readAddress = (): void => {
    this.#articleId = parseArticleId(window.location.pathname);
    this.#query =
      new URLSearchParams(window.location.search).get(QUERY_PARAM)?.trim() ??
      "";
  };

  /** Starts following the address; returns the matching disconnect. */
  connect = (): (() => void) => {
    if (this.#connections++ === 0) {
      this.#readAddress();
      window.addEventListener("popstate", this.#readAddress);
    }
    let connected = true;
    return () => {
      if (!connected) return;
      connected = false;
      if (--this.#connections === 0)
        window.removeEventListener("popstate", this.#readAddress);
    };
  };

  /** Pushes `?q=<query>` on the list; a whitespace-only query clears it. */
  submit = (query: string): void => {
    this.#query = query.trim();
    this.#pushList();
  };

  /** Clears the search and the category. */
  clearFilters = (): void => {
    this.category = ALL_CATEGORIES;
    this.submit("");
  };

  /** Opens one article; the search stays out of its address. */
  open = (id: number): void => {
    window.history.pushState(null, "", `${LIST_PATH}${id}/`);
    this.#articleId = id;
  };

  /** Back to the list, keeping the search. */
  showList = (): void => {
    this.#articleId = null;
    this.#pushList();
  };

  #pushList(): void {
    const url = new URL(LIST_PATH, window.location.href);
    if (this.#query) url.searchParams.set(QUERY_PARAM, this.#query);
    if (url.href !== window.location.href)
      window.history.pushState(null, "", url);
  }
}

export const articlesBrowse = new ArticlesBrowse();
