// Library program groups (FR-031/032). Pure: programs grouped by meditation
// category in the server's category order, "Uncategorized" last. A category
// with no programs gets no group, so it gets no chip and no heading.

import type { Category, Program } from "../../api/meditation";

export const UNCATEGORIZED = "uncategorized";

export type LibraryGroup = {
  /** Dropdown value and DOM id part: `category-<id>` or `uncategorized`. */
  key: CategoryFilter;
  /** `null` for the Uncategorized group. */
  category: Category | null;
  programs: Program[];
};

function categoryKey(id: number): CategoryFilter {
  return `category-${id}`;
}

export function groupPrograms(
  programs: readonly Program[],
  categories: readonly Category[],
): LibraryGroup[] {
  const known = new Set(categories.map((category) => category.id));
  const groups: LibraryGroup[] = categories
    .map((category) => ({
      key: categoryKey(category.id),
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

export type ProgramState = "completed" | "in-progress" | "not-started";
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

/** Where a program stands, from its 0..1 progress. */
export function programState(progress: number): ProgramState {
  if (progress >= 1) return "completed";
  return progress > 0 ? "in-progress" : "not-started";
}

/**
 * Keeps the programs matching the filter and drops groups left empty, so a
 * filter never shows a heading with nothing under it. A category filter
 * keeps that one group whole.
 */
export function filterGroups(
  groups: readonly LibraryGroup[],
  filter: ProgramFilter | CategoryFilter,
): LibraryGroup[] {
  if (filter === "all") return [...groups];
  if (isCategoryFilter(filter))
    return groups.filter((group) => group.key === filter);
  return groups
    .map((group) => ({
      ...group,
      programs: group.programs.filter(
        (program) => programState(program.progress) === filter,
      ),
    }))
    .filter((group) => group.programs.length > 0);
}
