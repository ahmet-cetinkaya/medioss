/**
 * The card-sized copy of a cover, for lists and thumbnails. Screens that show a
 * cover large keep the plain address, which serves the stored original.
 */
export function cardCoverUrl(url: string): string;
export function cardCoverUrl(url: string | null): string | null;
export function cardCoverUrl(url: string | null): string | null {
  if (url === null) return null;
  return `${url}${url.includes("?") ? "&" : "?"}size=card`;
}
