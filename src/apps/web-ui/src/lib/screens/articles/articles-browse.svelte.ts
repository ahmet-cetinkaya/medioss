// What the Articles screen shows, shared by the header search, the header
// category dropdown and the content: the open article (from the path), the
// search, the chosen category and the favorites view (`?q=`, `?category=` and
// `?favorites=1`, like the Library), and the category list, loaded once. No browser access at module top level:
// consumers call `connect()` from `onMount`; it reads the address and follows
// back/forward (`popstate`).

import {
  fetchArticleCategories,
  type ArticleCategory,
} from "$lib/api/articles";
import { parseArticleId } from "./article-id";
import {
  ALL_CATEGORIES,
  limitSearch,
  readFilters,
  writeFilters,
} from "./articles-address";

export { ALL_CATEGORIES };

/** The two values of the "Show articles" dropdown. */
export const SHOW_ALL = "all";
export const SHOW_FAVORITES = "favorites";

const LIST_PATH = "/articles/";

class ArticlesBrowse {
  #articleId = $state<number | null>(null);
  #query = $state("");
  #category = $state<string>(ALL_CATEGORIES);
  #favoritesOnly = $state(false);
  #categories = $state<ArticleCategory[]>([]);
  #categoriesLoad: Promise<void> | null = null;
  #connections = 0;

  /** The open article's id, or null for the list. */
  get articleId(): number | null {
    return this.#articleId;
  }

  /** The active search, trimmed; "" means none. */
  get query(): string {
    return this.#query;
  }

  /** Chosen category id as a string, or `ALL_CATEGORIES`. */
  get category(): string {
    return this.#category;
  }

  /** Choosing a category puts it in the address. */
  set category(value: string) {
    if (value === this.#category) return;
    this.#category = value;
    this.#pushList();
  }

  /** Whether only the caller's favorite articles are listed. */
  get favoritesOnly(): boolean {
    return this.#favoritesOnly;
  }

  /** The "Show articles" dropdown value; choosing puts it in the address. */
  get show(): string {
    return this.#favoritesOnly ? SHOW_FAVORITES : SHOW_ALL;
  }

  set show(value: string) {
    const favoritesOnly = value === SHOW_FAVORITES;
    if (favoritesOnly === this.#favoritesOnly) return;
    this.#favoritesOnly = favoritesOnly;
    this.#pushList();
  }

  /** The categories, once loaded; empty while loading or after a failure. */
  get categories(): readonly ArticleCategory[] {
    return this.#categories;
  }

  /** Whether a search or a category narrows the list. The favorites view
   *  is a view, not a narrowing: its own empty message covers it. */
  get filtered(): boolean {
    return this.#query !== "" || this.#category !== ALL_CATEGORIES;
  }

  /** Loads the categories one time, however many parts ask. A failure is
   *  passed on to every caller and the next call tries again. */
  loadCategories = (): Promise<void> => {
    this.#categoriesLoad ??= fetchArticleCategories()
      .then((loaded) => {
        this.#categories = loaded;
        this.#dropUnknownCategory();
      })
      .catch((error: unknown) => {
        this.#categoriesLoad = null;
        throw error;
      });
    return this.#categoriesLoad;
  };

  /** A category in the address that no longer exists is dropped, so the list
   *  is not empty. Only on the list: an open article keeps its address. */
  #dropUnknownCategory(): void {
    const unknown =
      this.#categories.length > 0 &&
      this.#category !== ALL_CATEGORIES &&
      !this.#categories.some((c) => String(c.id) === this.#category);
    if (!unknown) return;
    this.#category = ALL_CATEGORIES;
    if (this.#articleId === null)
      window.history.replaceState(null, "", this.#listUrl());
  }

  #readAddress = (): void => {
    this.#articleId = parseArticleId(window.location.pathname);
    const filters = readFilters(window.location.search);
    this.#query = filters.query;
    this.#category = filters.category;
    this.#favoritesOnly = filters.favorites;
    this.#dropUnknownCategory();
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
    this.#query = limitSearch(query);
    this.#pushList();
  };

  /** Clears the search and the category; the favorites view stays. */
  clearFilters = (): void => {
    this.#category = ALL_CATEGORIES;
    this.submit("");
  };

  /** Opens one article; the filters stay out of its address. */
  open = (id: number): void => {
    window.history.pushState(null, "", `${LIST_PATH}${id}/`);
    this.#articleId = id;
  };

  /** Back to the list, keeping the filters. */
  showList = (): void => {
    this.#articleId = null;
    this.#pushList();
  };

  #listUrl(): URL {
    const url = new URL(LIST_PATH, window.location.href);
    url.search = writeFilters({
      query: this.#query,
      category: this.#category,
      favorites: this.#favoritesOnly,
    });
    return url;
  }

  #pushList(): void {
    const url = this.#listUrl();
    if (url.href !== window.location.href)
      window.history.pushState(null, "", url);
  }
}

export const articlesBrowse = new ArticlesBrowse();
