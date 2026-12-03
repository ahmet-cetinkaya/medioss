/** The article id in `/articles/<id>/`, or null for the list address. */
export function parseArticleId(pathname: string): number | null {
  const match = /^\/articles\/(\d+)\/?$/.exec(pathname);
  return match ? Number(match[1]) : null;
}
