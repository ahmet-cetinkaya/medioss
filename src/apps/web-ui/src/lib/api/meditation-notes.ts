import type { Note } from "./meditation-types";
import { fetchPage } from "./page";
import { request } from "./request";

/** The caller's notes on one meditation, newest first, in batches. */
export const notesUrl = (id: number) => `/api/meditation/${id}/notes`;

export async function fetchNewestNote(id: number): Promise<Note | null> {
  const page = await fetchPage<Note>(notesUrl(id), null, {
    action: "notes.load",
    limit: 1,
  });
  return page.items[0] ?? null;
}

export async function createNote(id: number, text: string): Promise<Note> {
  return request(
    `/api/meditation/${id}/notes`,
    { method: "POST", body: JSON.stringify({ text }) },
    { action: "note.create" },
  );
}

export async function updateNote(
  id: number,
  noteId: number,
  text: string,
): Promise<void> {
  await request(
    `/api/meditation/${id}/notes/${noteId}`,
    { method: "PUT", body: JSON.stringify({ text }) },
    { action: "note.update" },
  );
}

export async function deleteNote(id: number, noteId: number): Promise<void> {
  await request(
    `/api/meditation/${id}/notes/${noteId}`,
    { method: "DELETE" },
    { action: "note.delete" },
  );
}
