import type { AdminTag, TagLabel } from "./meditation-types";
import { fetchAll } from "./page";
import { request } from "./request";

/** Admin list: every tag, unused ones included, all batches. */
export async function fetchAdminTags(): Promise<AdminTag[]> {
  return fetchAll<AdminTag>("/api/meditation/tags", "tags.load");
}

export async function createTag(name: string): Promise<TagLabel> {
  return request<TagLabel>(
    "/api/meditation/tags",
    { method: "POST", body: JSON.stringify({ name }) },
    { action: "tag.create" },
  );
}

export async function renameTag(id: number, name: string): Promise<void> {
  await request(
    `/api/meditation/tags/${id}`,
    { method: "PUT", body: JSON.stringify({ name }) },
    { action: "tag.rename" },
  );
}

export async function deleteTag(id: number): Promise<void> {
  await request(
    `/api/meditation/tags/${id}`,
    { method: "DELETE" },
    { action: "tag.delete" },
  );
}

/** Replaces the tags of one meditation with exactly `tagIds` (at most 10). */
export async function setMeditationTags(
  meditationId: number,
  tagIds: readonly number[],
): Promise<void> {
  await request(
    `/api/meditation/meditations/${meditationId}/tags`,
    { method: "PUT", body: JSON.stringify({ tag_ids: tagIds }) },
    { action: "meditation.tags" },
  );
}
