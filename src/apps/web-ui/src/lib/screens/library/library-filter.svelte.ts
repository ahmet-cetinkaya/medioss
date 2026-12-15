import type { CategoryFilter, LibraryFilter } from "./library-groups";

/** A category the dropdown offers: its group key and name (`null` for the
 *  Uncategorized group, which the dropdown names in the user's language). */
export type LibraryCategoryOption = {
  key: CategoryFilter;
  name: string | null;
};

/** The Library filter and the categories it offers, shared between the header
 *  dropdown and the content (which loads the categories and shows the
 *  favorites list), because they live in different components. */
export const libraryFilter = $state<{
  value: LibraryFilter;
  categories: LibraryCategoryOption[];
}>({ value: "all", categories: [] });
