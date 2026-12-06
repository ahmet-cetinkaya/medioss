import type { TagLabel } from "$lib/api/meditation-types";

export function getActiveFilterParts(
  query: string,
  tagIds: readonly number[],
  offeredTags: readonly TagLabel[],
): string[] {
  const parts: string[] = [];
  if (query) {
    parts.push(`“${query}”`);
  }
  if (tagIds.length > 0) {
    const tagMap = new Map(offeredTags.map((tag) => [tag.id, tag.name]));
    const names = tagIds.map((id) => tagMap.get(id) || `#${id}`).join(", ");
    parts.push(names);
  }
  return parts;
}
