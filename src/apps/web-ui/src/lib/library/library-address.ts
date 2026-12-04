// The Library filters as they sit in the page address (spec 0014, FR-016):
// `?q=<text>&len=<band>&tag=<id>&tag=<id>`. Reading is forgiving: an unknown
// band or a tag that is not a positive whole number is dropped.

import type { DurationBand } from "$lib/api/meditation-types";

export const QUERY_PARAM = "q";
export const LENGTH_PARAM = "len";
export const TAG_PARAM = "tag";
export const MAX_TAG_FILTERS = 10;

export const DURATION_BANDS: readonly DurationBand[] = [
  "under10",
  "10to20",
  "over20",
];

export interface LibraryAddress {
  query: string;
  duration: DurationBand | null;
  tagIds: number[];
}

export const emptyAddress = (): LibraryAddress => ({
  query: "",
  duration: null,
  tagIds: [],
});

export function readAddress(search: string): LibraryAddress {
  const params = new URLSearchParams(search);
  const band = params.get(LENGTH_PARAM);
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
    duration: DURATION_BANDS.find((value) => value === band) ?? null,
    tagIds,
  };
}

/** Writes the filters onto `url`, leaving every other parameter alone. */
export function writeAddress(url: URL, address: LibraryAddress): void {
  const { searchParams } = url;
  searchParams.delete(QUERY_PARAM);
  searchParams.delete(LENGTH_PARAM);
  searchParams.delete(TAG_PARAM);
  if (address.query) searchParams.set(QUERY_PARAM, address.query);
  if (address.duration) searchParams.set(LENGTH_PARAM, address.duration);
  for (const id of address.tagIds) searchParams.append(TAG_PARAM, String(id));
}

export const hasFilters = (address: LibraryAddress): boolean =>
  address.query !== "" ||
  address.duration !== null ||
  address.tagIds.length > 0;
