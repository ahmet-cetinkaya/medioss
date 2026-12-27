import type { CategoryFilter } from "./library-groups";

/** A category the dropdown offers: its group key and name (`null` for the
 *  programs without one, which the dropdown names in the user's language). */
export type LibraryCategoryOption = {
  key: CategoryFilter;
  name: string | null;
};

/** The categories the header dropdown offers, `null` until they are loaded.
 *  The content loads them; the dropdown lives in another component. The choice
 *  itself is in the page address (`libraryQuery.show`). */
export const libraryFilter = $state<{
  categories: LibraryCategoryOption[] | null;
}>({ categories: null });
