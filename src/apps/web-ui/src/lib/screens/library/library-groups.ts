// Library program groups (FR-031/032). Pure: programs grouped by meditation
// category in the server's category order, "Uncategorized" last. A category
// with no programs gets no group, so it gets no chip and no heading.

import type { Category, Program, ProgramState } from "../../api/meditation";

export const UNCATEGORIZED = "uncategorized";

export type LibraryGroup = {
  /** Dropdown value and DOM id part: `category-<id>` or `uncategorized`. */
  key: CategoryFilter;
  /** `null` for the Uncategorized group. */
  category: Category | null;
  programs: Program[];
};

export function groupPrograms(
  programs: readonly Program[],
  categories: readonly Category[],
): LibraryGroup[] {
  const known = new Set(categories.map((category) => category.id));
  const groups: LibraryGroup[] = categories
    .map((category) => ({
      key: categoryFilterOf(category.id),
      category,
      programs: programs.filter(
        (program) => program.category_id === category.id,
      ),
    }))
    .filter((group) => group.programs.length > 0);
  // A program whose category is unknown is still shown, as uncategorized.
  const rest = programs.filter(
    (program) =>
      program.category_id === null || !known.has(program.category_id),
  );
  if (rest.length > 0)
    groups.push({ key: UNCATEGORIZED, category: null, programs: rest });
  return groups;
}

export type ProgramFilter = "all" | ProgramState;
/** One category, by its group key: `category-<id>` or `uncategorized`. */
export type CategoryFilter = `category-${number}` | typeof UNCATEGORIZED;
/** The dropdown values: program states, one category, or the flat favorites
 *  list. */
export type LibraryFilter = ProgramFilter | CategoryFilter | "favorites";

export function isCategoryFilter(
  filter: LibraryFilter,
): filter is CategoryFilter {
  return filter === UNCATEGORIZED || filter.startsWith("category-");
}

export const categoryFilterOf = (id: number | null): CategoryFilter =>
  id === null ? UNCATEGORIZED : `category-${id}`;

/** The category id a filter asks the server for. */
export const categoryIdOf = (filter: CategoryFilter): number | "none" =>
  filter === UNCATEGORIZED ? "none" : Number(filter.slice("category-".length));

/** A category that is not offered is ignored, like an unknown tag. Until the
 *  offer is known (`null`), the chosen one stands. */
export function shownFilter(
  chosen: LibraryFilter,
  offered: readonly { key: CategoryFilter }[] | null,
): LibraryFilter {
  if (offered === null || !isCategoryFilter(chosen)) return chosen;
  return offered.some((option) => option.key === chosen) ? chosen : "all";
}
