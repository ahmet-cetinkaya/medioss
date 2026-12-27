/** The nearest ancestor that scrolls down the page, `null` for the window. On
 *  wide screens the shell's content pane scrolls, not the window. */
export function verticalScrollRoot(element: Element): Element | null {
  for (
    let parent = element.parentElement;
    parent;
    parent = parent.parentElement
  ) {
    if (parent === document.body || parent === document.documentElement)
      return null;
    if (/auto|scroll/.test(getComputedStyle(parent).overflowY)) return parent;
  }
  return null;
}
