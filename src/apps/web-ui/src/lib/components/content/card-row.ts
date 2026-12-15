// The sideways-scrolling row of cards that the Library and the Articles list
// show for each category.

/**
 * One horizontally scrolling row: cards keep their natural width and pack
 * from the left, so a short row never stretches. Negative margin + padding
 * keep focus rings and elevation unclipped.
 */
export const cardRowClass =
  "-mx-2 flex scroll-px-2 snap-x snap-proximity gap-4 overflow-x-auto px-2 py-2";

/**
 * Browsers skip scrolling a partly visible focus target, so a Tab into a
 * half-clipped card would leave it half-clipped. Bring it fully into view.
 */
export const revealFocused = (event: FocusEvent) =>
  (event.target as HTMLElement)
    .closest("li")
    ?.scrollIntoView({ inline: "nearest", block: "nearest" });
