import { describe, expect, test } from "bun:test";
import {
  actionForKey,
  applyFormat,
  ariaKeyShortcuts,
  changedSpan,
  FORMAT_ACTIONS,
  FORMAT_SHORTCUTS,
  type TextSelection,
} from "./markdown-format";

const select = (value: string, selected: string): TextSelection => {
  const start = value.indexOf(selected);
  return { value, start, end: start + selected.length };
};
const selectedText = ({ value, start, end }: TextSelection) =>
  value.slice(start, end);

describe("applyFormat wrap actions", () => {
  test("bold wraps the selection and keeps it selected", () => {
    const result = applyFormat("bold", select("a word b", "word"));
    expect(result.value).toBe("a **word** b");
    expect(selectedText(result)).toBe("word");
  });

  test("bold on a bold selection removes the marks", () => {
    const result = applyFormat("bold", select("a **word** b", "word"));
    expect(result.value).toBe("a word b");
    expect(selectedText(result)).toBe("word");
  });

  test("italic wraps, and a second press unwraps", () => {
    const wrapped = applyFormat("italic", select("a word b", "word"));
    expect(wrapped.value).toBe("a *word* b");
    expect(applyFormat("italic", wrapped).value).toBe("a word b");
  });

  test("italic does not unwrap the stars of a bold pair", () => {
    const result = applyFormat("italic", select("a **word** b", "word"));
    expect(result.value).toBe("a ***word*** b");
  });

  test("italic on a bold italic selection leaves the bold marks", () => {
    const result = applyFormat("italic", select("a ***word*** b", "word"));
    expect(result.value).toBe("a **word** b");
    expect(selectedText(result)).toBe("word");
  });

  test("bold on a bold italic selection leaves the italic marks", () => {
    const result = applyFormat("bold", select("a ***word*** b", "word"));
    expect(result.value).toBe("a *word* b");
    expect(selectedText(result)).toBe("word");
  });

  test("an empty selection inserts the marks around the caret", () => {
    const result = applyFormat("bold", { value: "ab", start: 1, end: 1 });
    expect(result).toEqual({ value: "a****b", start: 3, end: 3 });
  });

  test("code wraps a single line in backticks", () => {
    const result = applyFormat("code", select("use x here", "x"));
    expect(result.value).toBe("use `x` here");
  });

  test("code fences a multi-line selection", () => {
    const result = applyFormat("code", select("a\nb\nc", "a\nb"));
    expect(result.value).toBe("```\na\nb\n```\nc");
    expect(selectedText(result)).toBe("```\na\nb\n```");
  });
});

describe("applyFormat link", () => {
  test("wraps the selection and selects the address placeholder", () => {
    const result = applyFormat("link", select("see docs now", "docs"));
    expect(result.value).toBe("see [docs](https://) now");
    expect(selectedText(result)).toBe("https://");
  });

  test("an empty selection yields an empty label", () => {
    const result = applyFormat("link", { value: "", start: 0, end: 0 });
    expect(result.value).toBe("[](https://)");
    expect(selectedText(result)).toBe("https://");
  });
});

describe("applyFormat line prefixes", () => {
  test("heading prefixes the line, and again removes it", () => {
    const added = applyFormat("heading", select("intro\nTitle\nbody", "Title"));
    expect(added.value).toBe("intro\n## Title\nbody");
    expect(applyFormat("heading", added).value).toBe("intro\nTitle\nbody");
  });

  test("heading replaces a different heading level instead of stacking", () => {
    const result = applyFormat("heading", {
      value: "# Title",
      start: 2,
      end: 2,
    });
    expect(result.value).toBe("## Title");
  });

  test("list prefixes every selected line", () => {
    const result = applyFormat("list", select("x\na\nb\ny", "a\nb"));
    expect(result.value).toBe("x\n- a\n- b\ny");
  });

  test("list removes the prefix when every line has it", () => {
    const result = applyFormat("list", select("- a\n- b", "- a\n- b"));
    expect(result.value).toBe("a\nb");
  });

  test("a partly prefixed selection gets the prefix on every line", () => {
    const result = applyFormat("quote", select("> a\nb", "> a\nb"));
    expect(result.value).toBe("> > a\n> b");
  });

  test("a selection ending right after a line break leaves the next line alone", () => {
    const result = applyFormat("list", { value: "a\nb\nc", start: 0, end: 2 });
    expect(result.value).toBe("- a\nb\nc");
  });

  test("blank lines inside a multi-line selection get no prefix", () => {
    const value = "a\n\nb";
    const result = applyFormat("quote", { value, start: 0, end: value.length });
    expect(result.value).toBe("> a\n\n> b");
    const undone = applyFormat("quote", result);
    expect(undone.value).toBe(value);
  });

  test("a selection of only blank lines changes nothing", () => {
    const value = "a\n\n\nb";
    const result = applyFormat("list", { value, start: 2, end: 4 });
    expect(result.value).toBe(value);
  });

  test("quote works on an empty document", () => {
    const result = applyFormat("quote", { value: "", start: 0, end: 0 });
    expect(result).toEqual({ value: "> ", start: 2, end: 2 });
  });
});

describe("shortcuts", () => {
  const press = (code: string, extra = {}) => ({
    code,
    ctrlKey: true,
    metaKey: false,
    shiftKey: false,
    altKey: false,
    isComposing: false,
    ...extra,
  });

  test("every action has a distinct shortcut that maps back to it", () => {
    const seen = new Set<string>();
    for (const action of FORMAT_ACTIONS) {
      const { code, shift, alt, label } = FORMAT_SHORTCUTS[action];
      expect(actionForKey(press(code, { shiftKey: shift, altKey: alt }))).toBe(
        action,
      );
      seen.add(label);
    }
    expect(seen.size).toBe(FORMAT_ACTIONS.length);
  });

  test("Cmd works like Ctrl", () => {
    expect(actionForKey(press("KeyB", { ctrlKey: false, metaKey: true }))).toBe(
      "bold",
    );
  });

  test("a key press inside an IME composition is not a shortcut", () => {
    expect(actionForKey(press("KeyB", { isComposing: true }))).toBeNull();
  });

  test("a plain key or an unknown chord is not a shortcut", () => {
    expect(actionForKey(press("KeyB", { ctrlKey: false }))).toBeNull();
    expect(actionForKey(press("KeyZ"))).toBeNull();
    expect(actionForKey(press("KeyB", { shiftKey: true }))).toBeNull();
  });

  test("aria-keyshortcuts lists the Control and Meta spellings", () => {
    expect(ariaKeyShortcuts("bold")).toBe("Control+B Meta+B");
    expect(ariaKeyShortcuts("list")).toBe("Control+Shift+8 Meta+Shift+8");
  });
});

describe("changedSpan", () => {
  test("a wrap changes one span from the first to the last edit", () => {
    expect(changedSpan("word", "**word**")).toEqual({
      from: 0,
      to: 4,
      insert: "**word**",
    });
  });

  test("text around the edit stays out of the span", () => {
    expect(changedSpan("a word b", "a **word** b")).toEqual({
      from: 2,
      to: 6,
      insert: "**word**",
    });
    expect(changedSpan("a **word** b", "a word b")).toEqual({
      from: 2,
      to: 10,
      insert: "word",
    });
  });

  test("equal texts have no span", () => {
    expect(changedSpan("same", "same")).toBeNull();
  });

  test("applying the span to the old text gives the new text", () => {
    const pairs = [
      ["a\nb", "- a\n- b"],
      ["aaa", "aa"],
      ["", "> "],
      ["x*y*z", "x**y**z"],
    ];
    for (const [before, after] of pairs) {
      const { from, to, insert } = changedSpan(before, after)!;
      expect(before.slice(0, from) + insert + before.slice(to)).toBe(after);
    }
  });
});
