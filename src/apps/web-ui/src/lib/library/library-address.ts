// The Library filters as they sit in the page address (spec 0014, FR-016):
// `?q=<text>&tag=<id>&tag=<id>`. Reading is forgiving: a tag that is not a
// positive whole number is dropped.

export const QUERY_PARAM = "q";
export const TAG_PARAM = "tag";
export const MAX_TAG_FILTERS = 10;

export interface LibraryAddress {
  query: string;
  tagIds: number[];
}

export const emptyAddress = (): LibraryAddress => ({
  query: "",
  tagIds: [],
});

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
  };
}

/** Writes the filters onto `url`, leaving every other parameter alone. */
export function writeAddress(url: URL, address: LibraryAddress): void {
  const { searchParams } = url;
  searchParams.delete(QUERY_PARAM);
  searchParams.delete(TAG_PARAM);
  if (address.query) searchParams.set(QUERY_PARAM, address.query);
  for (const id of address.tagIds) searchParams.append(TAG_PARAM, String(id));
}

export const hasFilters = (address: LibraryAddress): boolean =>
  address.query !== "" || address.tagIds.length > 0;
