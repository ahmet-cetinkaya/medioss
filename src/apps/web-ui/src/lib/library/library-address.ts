// The Library filters as they sit in the page address (spec 0014, FR-016 and
// spec 0017, FR-017): `?q=<text>&tag=<id>&tag=<id>&show=<choice>`. Reading is
// forgiving: a tag or a choice that cannot be read is dropped.

import type { LibraryFilter } from "../screens/library/library-groups";

export const QUERY_PARAM = "q";
export const TAG_PARAM = "tag";
export const SHOW_PARAM = "show";
export const MAX_TAG_FILTERS = 10;

export interface LibraryAddress {
  query: string;
  tagIds: number[];
  /** The dropdown choice; "all" is not written. */
  show: LibraryFilter;
}

export const emptyAddress = (): LibraryAddress => ({
  query: "",
  tagIds: [],
  show: "all",
});

const SHOW_VALUE =
  /^(completed|in-progress|not-started|favorites|uncategorized|category-[1-9][0-9]*)$/;

const readShow = (value: string | null): LibraryFilter =>
  value !== null && SHOW_VALUE.test(value) ? (value as LibraryFilter) : "all";

export function readAddress(search: string): LibraryAddress {
  const params = new URLSearchParams(search);
  const tagIds = params
    .getAll(TAG_PARAM)
    .flatMap((value) => value.split(","))
    .map((value) => value.trim())
    .filter((value) => /^[1-9][0-9]*$/.test(value))
    .map(Number)
    .filter((id, index, all) => all.indexOf(id) === index)
    .slice(0, MAX_TAG_FILTERS);
  return {
    query: params.get(QUERY_PARAM)?.trim() ?? "",
    tagIds,
    show: readShow(params.get(SHOW_PARAM)),
  };
}

/** Writes the filters onto `url`, leaving every other parameter alone. */
export function writeAddress(url: URL, address: LibraryAddress): void {
  const { searchParams } = url;
  searchParams.delete(QUERY_PARAM);
  searchParams.delete(TAG_PARAM);
  searchParams.delete(SHOW_PARAM);
  if (address.query) searchParams.set(QUERY_PARAM, address.query);
  for (const id of address.tagIds) searchParams.append(TAG_PARAM, String(id));
  if (address.show !== "all") searchParams.set(SHOW_PARAM, address.show);
}

export const hasFilters = (address: LibraryAddress): boolean =>
  address.query !== "" || address.tagIds.length > 0;
