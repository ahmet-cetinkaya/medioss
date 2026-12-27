import { request } from "./request";

/** The signed-in user's favorite meditations, by name, in batches. */
export const FAVORITES_URL = "/api/meditation/favorites";

export async function favoriteMeditation(id: number): Promise<void> {
  await request(
    `/api/meditation/${id}/favorite`,
    { method: "PUT" },
    { action: "favorite.add" },
  );
}

export async function unfavoriteMeditation(id: number): Promise<void> {
  await request(
    `/api/meditation/${id}/favorite`,
    { method: "DELETE" },
    { action: "favorite.remove" },
  );
}
