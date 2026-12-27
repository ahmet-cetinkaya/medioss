import type { AdminTag, CountedCategory } from "$lib/api/meditation";

export type MeditationsData = {
  categories: CountedCategory[];
  uncategorizedCount: number;
  tags: AdminTag[];
};

/** Category filter: every program, only uncategorized ones, or one category id. */
export type CategoryFilter = "all" | "none" | number;

export const DESCRIPTION_MAX = 2000;

export const descriptionLength = (text: string) => [...text].length;

// `/admin/meditations/` → null; `/admin/meditations/12/` → 12.
export function parseProgramId(pathname: string): number | null {
  const match = pathname.match(/^\/admin\/meditations\/(\d+)\/?$/);
  return match ? Number(match[1]) : null;
}

/** Copy of `list` with the items at `from` and `to` swapped. */
export function swapped<T>(list: readonly T[], from: number, to: number): T[] {
  const next = [...list];
  [next[from], next[to]] = [next[to], next[from]];
  return next;
}

/** Normalizes a tag name: trims leading/trailing whitespace and collapses inner whitespace runs. */
export function normalizeTagName(name: string): string {
  return name.trim().replace(/\s+/g, " ");
}

/** Validates a tag name: 1 to 40 characters, no control characters. */
export function validateTagName(name: string): boolean {
  const normalized = normalizeTagName(name);
  if (normalized.length < 1 || normalized.length > 40) return false;
  if (/\p{Cc}/u.test(normalized)) return false;
  return true;
}

/** Whether more tags can be selected (at most 10). */
export function canSelectMoreTags(selectedCount: number): boolean {
  return selectedCount < 10;
}
