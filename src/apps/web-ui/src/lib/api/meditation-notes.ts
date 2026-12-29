import type { Note } from "./meditation-types";
import { request } from "./request";

/** The caller's notes on one meditation, newest first, in batches. */
export const notesUrl = (id: number) => `/api/meditation/${id}/notes`;

export async function createNote(
  id: number,
  text: string,
  signal?: AbortSignal,
): Promise<Note> {
  return request(
    `/api/meditation/${id}/notes`,
    { method: "POST", body: JSON.stringify({ text }), signal },
    { action: "note.create" },
  );
}

export async function deleteNote(id: number, noteId: number): Promise<void> {
  await request(
    `/api/meditation/${id}/notes/${noteId}`,
    { method: "DELETE" },
    { action: "note.delete" },
  );
}
