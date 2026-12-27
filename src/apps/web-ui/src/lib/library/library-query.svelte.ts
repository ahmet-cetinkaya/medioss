// The Library filters, kept in the address (plan D10, spec 0002 FR-033 and
// spec 0014 FR-016): the search as `?q=` and the
// chosen tags as repeated `?tag=`. Shared by the shell's header search and the
// Library content. No browser access at module top level: consumers call
// `connect()` from `onMount`; it reads the address and follows back/forward
// (`popstate`).

import {
  emptyAddress,
  MAX_TAG_FILTERS,
  readAddress,
  writeAddress,
  type LibraryAddress,
} from "./library-address";
import type { LibraryFilter } from "../screens/library/library-groups";

class LibraryQuery {
  #address = $state<LibraryAddress>(emptyAddress());
  #connections = 0;

  /** The active query, trimmed; "" means no search. */
  get query(): string {
    return this.#address.query;
  }

  /** The chosen tag ids; a meditation must carry all of them. */
  get tagIds(): readonly number[] {
    return this.#address.tagIds;
  }

  /** The dropdown choice. */
  get show(): LibraryFilter {
    return this.#address.show;
  }

  /** Whether any search or tag filter is set. */
  get filtered(): boolean {
    return this.#address.query !== "" || this.#address.tagIds.length > 0;
  }

  #onPopState = (): void => {
    this.#address = readAddress(window.location.search);
  };

  /** Starts following the address; returns the matching disconnect. */
  connect = (): (() => void) => {
    if (this.#connections++ === 0) {
      this.#address = readAddress(window.location.search);
      window.addEventListener("popstate", this.#onPopState);
    }
    let connected = true;
    return () => {
      if (!connected) return;
      connected = false;
      if (--this.#connections === 0)
        window.removeEventListener("popstate", this.#onPopState);
    };
  };

  /** Pushes `?q=<query>`; a whitespace-only query clears the search. */
  submit = (query: string): void => {
    this.#push({ ...this.#address, query: query.trim() });
  };

  /** Pushes the address without the search, keeping the tags. */
  clear = (): void => {
    this.#push({ ...this.#address, query: "" });
  };

  /** Pushes the dropdown choice, so Back and a reload restore it. */
  choose = (show: LibraryFilter): void => {
    this.#push({ ...this.#address, show });
  };

  /** Adds or removes one tag from the chosen tags. */
  toggleTag = (id: number): void => {
    const chosen = this.#address.tagIds;
    const tagIds = chosen.includes(id)
      ? chosen.filter((tagId) => tagId !== id)
      : [...chosen, id].slice(0, MAX_TAG_FILTERS);
    this.#push({ ...this.#address, tagIds });
  };

  /** Pushes the address with no search or tag. */
  clearAll = (): void => {
    this.#push({ ...emptyAddress(), show: this.#address.show });
  };

  #push(next: LibraryAddress): void {
    const url = new URL(window.location.href);
    writeAddress(url, next);
    if (url.href !== window.location.href)
      window.history.pushState(window.history.state, "", url);
    this.#address = next;
  }
}

export const libraryQuery = new LibraryQuery();
