// The name of the item a detail screen shows (a program or an article),
// lifted from the screen content to its logic-free wrapper, which passes it to
// AppShell: the name becomes the page's h1 (in the content) and the document
// title. The content clears it when it unmounts, so a stale name never shows.

export const detailTitle = $state<{ name: string | undefined }>({
  name: undefined,
});

/** Publishes `name` until the calling effect re-runs or is destroyed. */
export function publishDetailTitle(name: string | undefined): () => void {
  detailTitle.name = name;
  return () => {
    detailTitle.name = undefined;
  };
}
