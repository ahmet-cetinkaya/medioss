import type { DurationBand, TagLabel } from "$lib/api/meditation-types";

export function getActiveFilterParts(
  query: string,
  duration: DurationBand | null,
  tagIds: readonly number[],
  offeredTags: readonly TagLabel[],
  labels: {
    under10: string;
    to20: string;
    over20: string;
  },
): string[] {
  const parts: string[] = [];
  if (query) {
    parts.push(`“${query}”`);
  }
  if (duration === "under10") {
    parts.push(labels.under10);
  } else if (duration === "10to20") {
    parts.push(labels.to20);
  } else if (duration === "over20") {
    parts.push(labels.over20);
  }
  if (tagIds.length > 0) {
    const tagMap = new Map(offeredTags.map((tag) => [tag.id, tag.name]));
    const names = tagIds.map((id) => tagMap.get(id) || `#${id}`).join(", ");
    parts.push(names);
  }
  return parts;
}
