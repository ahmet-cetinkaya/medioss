/** The server is asked once the typing pauses for this long. */
const SEARCH_DELAY_MS = 200;

/**
 * The trimmed text of a search field once the typing pauses; clearing the
 * field applies at once. Call it while a component is set up.
 */
export function pausedSearch(read: () => string): { readonly text: string } {
  let asked = $state("");
  $effect(() => {
    const text = read().trim();
    if (text === "") {
      asked = "";
      return;
    }
    const timer = setTimeout(() => (asked = text), SEARCH_DELAY_MS);
    return () => clearTimeout(timer);
  });
  return {
    get text() {
      return asked;
    },
  };
}
