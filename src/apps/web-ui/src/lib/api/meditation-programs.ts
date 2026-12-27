import type {
  Category,
  Program,
  ProgramState,
  ContinueProgram,
  RecentProgram,
  MoveDirection,
  ProgramDetail,
} from "./meditation-types";
import type { Page } from "./page";
import { request } from "./request";

const PROGRAMS = "/api/meditation/programs";

/** One category row of the overview with its first programs. */
export type ProgramGroupRow = {
  /** `null` for the programs without a category. */
  category: Category | null;
  programs: Page<Program>;
};

/** What the program list is narrowed by. */
export type ProgramListFilter = {
  state?: ProgramState;
  /** An id, or `none` for the programs without one. */
  category?: number | "none";
  search?: string;
  /** Leaves out the programs that already hold this meditation. */
  notContaining?: number;
  /** By category first, so a grouped view only grows at its end. */
  order?: "category";
};

/** Rows are told apart by category; no category has the id 0. */
export const programGroupKey = (row: ProgramGroupRow) => row.category?.id ?? 0;

function withParameters(path: string, parameters: URLSearchParams): string {
  const query = parameters.toString();
  return query ? `${path}?${query}` : path;
}

export function programsUrl({
  state,
  category,
  search,
  notContaining,
  order,
}: ProgramListFilter = {}): string {
  const parameters = new URLSearchParams();
  if (state) parameters.set("state", state);
  if (category !== undefined) parameters.set("category", String(category));
  if (search) parameters.set("q", search);
  if (notContaining !== undefined)
    parameters.set("not_containing", String(notContaining));
  if (order) parameters.set("order", order);
  return withParameters(PROGRAMS, parameters);
}

export function programGroupsUrl(state?: ProgramState): string {
  const parameters = new URLSearchParams();
  if (state) parameters.set("state", state);
  return withParameters(`${PROGRAMS}/groups`, parameters);
}

export async function fetchProgram(id: number): Promise<ProgramDetail> {
  return request<ProgramDetail>(`/api/meditation/programs/${id}`, undefined, {
    action: "program.load",
  });
}

/** A program's meditations in program order, in batches, with their total. */
export const programMembersUrl = (id: number) => `${PROGRAMS}/${id}/members`;

export async function fetchContinueProgram(): Promise<ContinueProgram | null> {
  return (
    (await request<ContinueProgram | undefined>(
      "/api/meditation/continue",
      undefined,
      { action: "continue.load" },
    )) ?? null
  );
}

export async function fetchRecentPrograms(
  limit?: number,
): Promise<RecentProgram[]> {
  const query = limit !== undefined ? `?limit=${limit}` : "";
  return request<RecentProgram[]>(
    `/api/meditation/recent-programs${query}`,
    undefined,
    { action: "recentPrograms.load" },
  );
}

export async function createProgram(
  title: string,
  description: string | null,
  cover: File | null,
): Promise<Program> {
  const form = new FormData();
  form.append("title", title);
  if (description) form.append("description", description);
  if (cover) form.append("cover", cover);
  return request<Program>(
    "/api/meditation/programs",
    { method: "POST", body: form },
    { action: "program.create" },
  );
}

export async function updateProgram(
  programId: number,
  title: string,
  description: string | null,
): Promise<void> {
  await request(
    `/api/meditation/programs/${programId}`,
    {
      method: "PUT",
      body: JSON.stringify({ title, description }),
    },
    { action: "program.update" },
  );
}

export async function replaceProgramCover(
  programId: number,
  cover: File,
): Promise<void> {
  const form = new FormData();
  form.append("cover", cover);
  await request(
    `/api/meditation/programs/${programId}/cover`,
    { method: "PUT", body: form },
    { action: "program.cover" },
  );
}

export async function deleteProgram(id: number): Promise<void> {
  await request(
    `/api/meditation/programs/${id}`,
    { method: "DELETE" },
    { action: "program.delete" },
  );
}

export async function removeProgramCover(id: number): Promise<void> {
  await request(
    `/api/meditation/programs/${id}/cover`,
    { method: "DELETE" },
    { action: "program.cover.remove" },
  );
}

export async function assignCategory(
  programId: number,
  categoryId: number | null,
): Promise<void> {
  await request(
    `/api/meditation/programs/${programId}/category`,
    { method: "PUT", body: JSON.stringify({ category_id: categoryId }) },
    { action: "program.category" },
  );
}

export async function addMember(
  programId: number,
  meditationId: number,
): Promise<void> {
  await request(
    `/api/meditation/programs/${programId}/members`,
    { method: "POST", body: JSON.stringify({ meditation_id: meditationId }) },
    { action: "program.member.add" },
  );
}

export async function removeMember(
  programId: number,
  meditationId: number,
): Promise<void> {
  await request(
    `/api/meditation/programs/${programId}/members/${meditationId}`,
    { method: "DELETE" },
    { action: "program.member.remove" },
  );
}

/** One place up or down. `neighborId` is the member seen beside it, `null`
 *  when that one was not loaded; refused (409) when it no longer is. */
export async function moveMember(
  programId: number,
  meditationId: number,
  direction: MoveDirection,
  neighborId: number | null,
): Promise<void> {
  await request(
    `/api/meditation/programs/${programId}/members/${meditationId}/move`,
    {
      method: "POST",
      body: JSON.stringify({ direction, neighbor_id: neighborId }),
    },
    { action: "program.member.move" },
  );
}

/** The signed-in user's favorite programs, by title, in batches. */
export const FAVORITE_PROGRAMS_URL = "/api/meditation/programs/favorites";

export async function favoriteProgram(id: number): Promise<void> {
  await request(
    `/api/meditation/programs/${id}/favorite`,
    { method: "PUT" },
    { action: "programFavorite.add" },
  );
}

export async function unfavoriteProgram(id: number): Promise<void> {
  await request(
    `/api/meditation/programs/${id}/favorite`,
    { method: "DELETE" },
    { action: "programFavorite.remove" },
  );
}

/** Same-origin media and download addresses (used by `<img>`, `<audio>`, `<a>`). */
export function programCoverUrl(id: number, version?: number): string {
  const url = `/api/meditation/programs/${id}/cover`;
  return version === undefined ? url : `${url}?v=${version}`;
}
export const meditationAudioUrl = (id: number) => `/api/meditation/${id}/audio`;
export const meditationDownloadUrl = (id: number) =>
  `/api/meditation/${id}/download`;
