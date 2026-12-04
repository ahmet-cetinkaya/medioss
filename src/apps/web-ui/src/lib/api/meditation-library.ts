import type { DurationBand, Meditation, TagLabel } from "./meditation-types";
import { request } from "./request";

export async function fetchMeditation(id: number): Promise<Meditation> {
  return request<Meditation>(`/api/meditation/${id}`, undefined, {
    action: "meditation.load",
  });
}

export interface LibraryFilters {
  query?: string;
  duration?: DurationBand | null;
  tagIds?: readonly number[];
}

/** The `/library` request address for a set of filters; empty filters add no
 * parameter, so the plain list keeps its old address. */
export function libraryUrl(filters: LibraryFilters = {}): string {
  const params = new URLSearchParams();
  const q = filters.query?.trim();
  if (q) params.set("q", q);
  if (filters.duration) params.set("duration", filters.duration);
  if (filters.tagIds?.length) params.set("tag", filters.tagIds.join(","));
  const search = params.toString();
  return `/api/meditation/library${search ? `?${search}` : ""}`;
}

export async function fetchLibrary(
  filters: LibraryFilters | string = {},
): Promise<Meditation[]> {
  const resolved = typeof filters === "string" ? { query: filters } : filters;
  return request<Meditation[]>(libraryUrl(resolved), undefined, {
    action: "library.load",
  });
}

/** The tags the Library offers: only those in use on a listed meditation. */
export async function fetchOfferedTags(): Promise<TagLabel[]> {
  return request<TagLabel[]>("/api/meditation/library/tags", undefined, {
    action: "library.tags",
  });
}

export async function fetchDailySuggestion(): Promise<Meditation | null> {
  return (
    (await request<Meditation | undefined>(
      "/api/meditation/daily-suggestion",
      undefined,
      { action: "suggestion.load" },
    )) ?? null
  );
}

export async function uploadAudio(
  file: File,
  name: string,
  programId: number,
  description: string | null = null,
): Promise<Meditation> {
  const form = new FormData();
  form.append("file", file);
  form.append("name", name);
  form.append("program_id", String(programId));
  if (description) form.append("description", description);
  return request<Meditation>(
    "/api/meditation/audio",
    { method: "POST", body: form },
    { action: "audio.upload" },
  );
}

export async function deleteMeditation(id: number): Promise<void> {
  await request(
    `/api/meditation/${id}`,
    { method: "DELETE" },
    { action: "meditation.delete" },
  );
}

export async function renameMeditation(
  id: number,
  name: string,
): Promise<Meditation> {
  return request(
    `/api/meditation/meditations/${id}/name`,
    { method: "PUT", body: JSON.stringify({ name }) },
    { action: "meditation.rename" },
  );
}

export async function updateMeditationDescription(
  id: number,
  description: string | null,
): Promise<Meditation> {
  return request<Meditation>(
    `/api/meditation/meditations/${id}`,
    { method: "PUT", body: JSON.stringify({ description }) },
    { action: "meditation.description" },
  );
}

/** Prefills an editable name from a file name: strip the extension, break
 * separator characters, Title Case each word (spec FR-024). */
export function titleCaseFromFile(fileName: string): string {
  const stem = fileName.replace(/\.[^.]+$/, "");
  return stem
    .split(/[-_.\s]+/)
    .filter(Boolean)
    .map((word) => word.charAt(0).toUpperCase() + word.slice(1))
    .join(" ");
}
