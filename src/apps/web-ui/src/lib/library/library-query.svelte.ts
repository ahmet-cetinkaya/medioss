// The Library filters, kept in the address (plan D10, spec 0002 FR-033 and
// spec 0014 FR-016): the search as `?q=`, the length band as `?len=` and the
// chosen tags as repeated `?tag=`. Shared by the shell's header search and the
// Library content. No browser access at module top level: consumers call
// `connect()` from `onMount`; it reads the address and follows back/forward
// (`popstate`).

import type { DurationBand } from "$lib/api/meditation-types";
import {
  emptyAddress,
  MAX_TAG_FILTERS,
  readAddress,
  writeAddress,
  type LibraryAddress,
} from "./library-address";

class LibraryQuery {
  #address = $state<LibraryAddress>(emptyAddress());
  #connections = 0;

  /** The active query, trimmed; "" means no search. */
  get query(): string {
    return this.#address.query;
  }

  /** The chosen length band, or null for all lengths. */
  get duration(): DurationBand | null {
    return this.#address.duration;
  }

  /** The chosen tag ids; a meditation must carry all of them. */
  get tagIds(): readonly number[] {
    return this.#address.tagIds;
  }

  /** Whether any search, length or tag filter is set. */
  get filtered(): boolean {
    return (
      this.#address.query !== "" ||
      this.#address.duration !== null ||
      this.#address.tagIds.length > 0
    );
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

  /** Pushes the address without the search, keeping length and tags. */
  clear = (): void => {
    this.#push({ ...this.#address, query: "" });
  };

  /** Chooses a length band, or all lengths with null. */
  setDuration = (duration: DurationBand | null): void => {
    this.#push({ ...this.#address, duration });
  };

  /** Adds or removes one tag from the chosen tags. */
  toggleTag = (id: number): void => {
    const chosen = this.#address.tagIds;
    const tagIds = chosen.includes(id)
      ? chosen.filter((tagId) => tagId !== id)
      : [...chosen, id].slice(0, MAX_TAG_FILTERS);
    this.#push({ ...this.#address, tagIds });
  };

  /** Pushes the address with no search, length or tag. */
  clearAll = (): void => {
    this.#push(emptyAddress());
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
