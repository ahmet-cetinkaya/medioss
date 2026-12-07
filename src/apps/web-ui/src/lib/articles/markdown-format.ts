/** Markdown formatting actions of the article editor toolbar. */
export const FORMAT_ACTIONS = [
  "bold",
  "italic",
  "heading",
  "link",
  "list",
  "quote",
  "code",
] as const;

export type FormatAction = (typeof FORMAT_ACTIONS)[number];

/** A text value with the selection (start inclusive, end exclusive) in it. */
export type TextSelection = {
  value: string;
  start: number;
  end: number;
};

const BOLD_MARK = "**";
const ITALIC_MARK = "*";
const BOLD_ITALIC_MARK = "***";
const CODE_MARK = "`";
const CODE_FENCE = "```";
const HEADING_PREFIX = "## ";
const LIST_PREFIX = "- ";
const QUOTE_PREFIX = "> ";
const LINK_URL_PLACEHOLDER = "https://";

/** Applies `action` to the selection; a second application undoes it. */
export function applyFormat(
  action: FormatAction,
  text: TextSelection,
): TextSelection {
  switch (action) {
    case "bold":
      return toggleWrap(text, BOLD_MARK);
    case "italic":
      return toggleWrap(text, ITALIC_MARK);
    case "code":
      return hasLineBreak(text) ? fenceCode(text) : toggleWrap(text, CODE_MARK);
    case "link":
      return insertLink(text);
    case "heading":
      return toggleLinePrefix(text, HEADING_PREFIX);
    case "list":
      return toggleLinePrefix(text, LIST_PREFIX);
    case "quote":
      return toggleLinePrefix(text, QUOTE_PREFIX);
  }
}

const hasLineBreak = ({ value, start, end }: TextSelection) =>
  value.slice(start, end).includes("\n");

function splice(
  text: TextSelection,
  from: number,
  to: number,
  replacement: string,
): string {
  return text.value.slice(0, from) + replacement + text.value.slice(to);
}

/** Wraps the selection in `mark`, or removes `mark` when it already wraps it. */
function toggleWrap(text: TextSelection, mark: string): TextSelection {
  const { value, start, end } = text;
  const before = value.slice(0, start);
  const after = value.slice(end);
  // Italic inside a bold italic run (`***x***`) leaves the bold pair behind.
  if (
    mark === ITALIC_MARK &&
    before.endsWith(BOLD_ITALIC_MARK) &&
    after.startsWith(BOLD_ITALIC_MARK)
  ) {
    return {
      value: splice(
        text,
        start - mark.length,
        end + mark.length,
        value.slice(start, end),
      ),
      start: start - mark.length,
      end: end - mark.length,
    };
  }
  // Bold is also an italic run (`***x***`), so the italic mark alone must not
  // read the stars of a bold pair as its own.
  if (
    before.endsWith(mark) &&
    after.startsWith(mark) &&
    isOwnMark(text, mark)
  ) {
    return {
      value: splice(
        text,
        start - mark.length,
        end + mark.length,
        value.slice(start, end),
      ),
      start: start - mark.length,
      end: end - mark.length,
    };
  }
  return {
    value: `${before}${mark}${value.slice(start, end)}${mark}${after}`,
    start: start + mark.length,
    end: end + mark.length,
  };
}

/** False when the mark beside the selection is part of a longer star run. */
function isOwnMark(text: TextSelection, mark: string): boolean {
  if (mark !== ITALIC_MARK) return true;
  const { value, start, end } = text;
  return value[start - 2] !== ITALIC_MARK && value[end + 1] !== ITALIC_MARK;
}

function fenceCode(text: TextSelection): TextSelection {
  const { value, start, end } = text;
  const open = start === 0 || value[start - 1] === "\n" ? "" : "\n";
  const close = end === value.length || value[end] === "\n" ? "" : "\n";
  const fenced = `${open}${CODE_FENCE}\n${value.slice(start, end)}\n${CODE_FENCE}${close}`;
  return {
    value: splice(text, start, end, fenced),
    start: start + open.length,
    end: start + fenced.length - close.length,
  };
}

/** `[selection](https://)` with the address selected, ready to type over. */
function insertLink(text: TextSelection): TextSelection {
  const { value, start, end } = text;
  const label = value.slice(start, end);
  const link = `[${label}](${LINK_URL_PLACEHOLDER})`;
  const urlStart = start + label.length + 3;
  return {
    value: splice(text, start, end, link),
    start: urlStart,
    end: urlStart + LINK_URL_PLACEHOLDER.length,
  };
}

/** Adds `prefix` to every line the selection touches, or removes it. Blank
 *  lines inside a multi-line selection are left alone. */
function toggleLinePrefix(text: TextSelection, prefix: string): TextSelection {
  const { value, start, end } = text;
  // A selection that ends right after a line break does not touch the next line.
  const lastTouched = end > start && value[end - 1] === "\n" ? end - 1 : end;
  const blockStart = value.lastIndexOf("\n", start - 1) + 1;
  const lineEnd = value.indexOf("\n", lastTouched);
  const blockEnd = lineEnd === -1 ? value.length : lineEnd;
  const lines = value.slice(blockStart, blockEnd).split("\n");
  const skipBlank = lines.length > 1;
  const counted = lines.filter((line) => !(skipBlank && line === ""));
  const allPrefixed =
    counted.length > 0 && counted.every((line) => line.startsWith(prefix));
  const changedLines = lines.map((line) => {
    if (skipBlank && line === "") return line;
    return allPrefixed ? line.slice(prefix.length) : addPrefix(line, prefix);
  });
  const changed = changedLines.join("\n");
  const firstLineDelta = changedLines[0].length - lines[0].length;
  return {
    value: splice(text, blockStart, blockEnd, changed),
    start: Math.max(blockStart, start + firstLineDelta),
    end: end + changed.length - (blockEnd - blockStart),
  };
}

/** A heading replaces any heading marks already on the line instead of stacking. */
function addPrefix(line: string, prefix: string): string {
  if (prefix !== HEADING_PREFIX) return `${prefix}${line}`;
  return `${prefix}${line.replace(/^#{1,6}\s+/, "")}`;
}

type Shortcut = {
  /** `KeyboardEvent.code`, so the shortcut ignores the keyboard layout. */
  code: string;
  shift: boolean;
  alt: boolean;
  /** Human-readable form, e.g. "Ctrl+B". */
  label: string;
};

const shortcut = (
  code: string,
  label: string,
  { shift = false, alt = false } = {},
): Shortcut => ({ code, shift, alt, label });

/** Ctrl (or Cmd on macOS) plus these keys format the selection. */
export const FORMAT_SHORTCUTS: Record<FormatAction, Shortcut> = {
  bold: shortcut("KeyB", "Ctrl+B"),
  italic: shortcut("KeyI", "Ctrl+I"),
  heading: shortcut("KeyH", "Ctrl+Alt+H", { alt: true }),
  link: shortcut("KeyK", "Ctrl+K"),
  list: shortcut("Digit8", "Ctrl+Shift+8", { shift: true }),
  quote: shortcut("Digit9", "Ctrl+Shift+9", { shift: true }),
  code: shortcut("KeyE", "Ctrl+E"),
};

/** The `aria-keyshortcuts` value: both the Control and the Meta spelling. */
export const ariaKeyShortcuts = (action: FormatAction): string => {
  const { label } = FORMAT_SHORTCUTS[action];
  const keys = label.replace("Ctrl+", "");
  return `Control+${keys} Meta+${keys}`;
};

type KeyEvent = Pick<
  KeyboardEvent,
  "code" | "ctrlKey" | "metaKey" | "shiftKey" | "altKey" | "isComposing"
>;

/** The formatting action a key press asks for, if any. */
export function actionForKey(event: KeyEvent): FormatAction | null {
  // A key that belongs to an IME composition is not a shortcut.
  if (event.isComposing || (!event.ctrlKey && !event.metaKey)) return null;
  return (
    FORMAT_ACTIONS.find((action) => {
      const { code, shift, alt } = FORMAT_SHORTCUTS[action];
      return (
        event.code === code && event.shiftKey === shift && event.altKey === alt
      );
    }) ?? null
  );
}

/** The smallest edit that turns `before` into `after`: replace
 *  `before[from, to)` with `insert`. Lets the editor change only that span, so
 *  the browser keeps the change on its undo stack. `null` when nothing changed. */
export function changedSpan(
  before: string,
  after: string,
): { from: number; to: number; insert: string } | null {
  if (before === after) return null;
  let from = 0;
  const shortest = Math.min(before.length, after.length);
  while (from < shortest && before[from] === after[from]) from++;
  let tail = 0;
  while (
    tail < shortest - from &&
    before[before.length - 1 - tail] === after[after.length - 1 - tail]
  )
    tail++;
  return {
    from,
    to: before.length - tail,
    insert: after.slice(from, after.length - tail),
  };
}
