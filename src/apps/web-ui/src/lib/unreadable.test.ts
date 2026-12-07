import { describe, expect, test } from "bun:test";
import {
  UNREADABLE_NAME_MARKER,
  UNREADABLE_NOTE_MARKER,
  formatUnreadableDisplay,
  formatUnreadableEdit,
  isUnreadableValue,
} from "./unreadable";

describe("unreadable value handling", () => {
  test("detects unreadable markers", () => {
    expect(isUnreadableValue(UNREADABLE_NOTE_MARKER)).toBe(true);
    expect(isUnreadableValue(UNREADABLE_NAME_MARKER)).toBe(true);
    expect(isUnreadableValue("\u0000unreadable:custom")).toBe(true);
    expect(isUnreadableValue("Regular note")).toBe(false);
    expect(isUnreadableValue(null)).toBe(false);
    expect(isUnreadableValue(undefined)).toBe(false);
  });

  test("formats unreadable values for display", () => {
    expect(
      formatUnreadableDisplay(UNREADABLE_NOTE_MARKER, "Fallback text"),
    ).toBe("Fallback text");
    expect(formatUnreadableDisplay("Hello", "Fallback text")).toBe("Hello");
    expect(formatUnreadableDisplay(null, "Fallback text")).toBe("");
  });

  test("formats unreadable values for editing", () => {
    expect(formatUnreadableEdit(UNREADABLE_NOTE_MARKER)).toBe("");
    expect(formatUnreadableEdit(UNREADABLE_NAME_MARKER)).toBe("");
    expect(formatUnreadableEdit("My note")).toBe("My note");
    expect(formatUnreadableEdit(null)).toBe("");
  });
});
