const UNREADABLE_PREFIX = "\u0000unreadable:";
export const UNREADABLE_NOTE_MARKER = `${UNREADABLE_PREFIX}note`;
export const UNREADABLE_NAME_MARKER = `${UNREADABLE_PREFIX}name`;

export const isUnreadableValue = (value: string | null | undefined): boolean =>
  typeof value === "string" && value.startsWith(UNREADABLE_PREFIX);

export const formatUnreadableDisplay = (
  value: string | null | undefined,
  fallback: string,
): string => (isUnreadableValue(value) ? fallback : (value ?? ""));

export const formatUnreadableEdit = (
  value: string | null | undefined,
): string => (isUnreadableValue(value) ? "" : (value ?? ""));
