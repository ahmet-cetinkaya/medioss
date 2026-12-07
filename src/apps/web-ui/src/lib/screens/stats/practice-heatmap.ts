// Pure model for the practice heatmap: one cell per calendar day, in week
// columns starting on Monday, with an intensity level 0..HEATMAP_LEVELS
// derived from that day's practiced minutes (the figure statistics already hold).

import { isCustomRange } from "../../api/date-range";
import type {
  StatisticsDay,
  StatisticsRange,
} from "../../api/meditation-types";

export const HEATMAP_LEVELS = 4;
const DAYS_PER_WEEK = 7;
export const MIN_WEEKS = 26;
export const MAX_WEEKS = 52;

export type HeatmapCell = {
  date: string;
  minutes: number;
  /** 0 means no practice; 1..HEATMAP_LEVELS scales with the busiest day. */
  level: number;
  /** Days after `end` in the last week are padding and have no date. */
};

export type HeatmapWeek = (HeatmapCell | null)[];

const toIso = (date: Date): string => date.toISOString().slice(0, 10);

const parseIso = (iso: string): Date => new Date(`${iso}T00:00:00Z`);

const addDays = (date: Date, days: number): Date =>
  new Date(date.getTime() + days * 86_400_000);

/** Monday-based weekday index, 0..6. */
const weekdayIndex = (date: Date): number =>
  (date.getUTCDay() + DAYS_PER_WEEK - 1) % DAYS_PER_WEEK;

function rangeStart(range: StatisticsRange, end: Date, weeks: number): Date {
  if (isCustomRange(range)) return parseIso(range.from);
  if (range === "today") return end;
  if (range === "last30") return addDays(end, -29);
  const gridEnd = addDays(end, -weekdayIndex(end));
  return addDays(gridEnd, -(weeks - 1) * DAYS_PER_WEEK);
}

export function heatmapLevel(minutes: number, maxMinutes: number): number {
  if (minutes <= 0 || maxMinutes <= 0) return 0;
  return Math.max(1, Math.ceil((minutes / maxMinutes) * HEATMAP_LEVELS));
}

/** Weeks that fit `availableWidth` px at `pitch` px per column, clamped to the supported span. */
export function weeksThatFit(availableWidth: number, pitch: number): number {
  const fit = Math.floor(availableWidth / pitch);
  return Math.min(MAX_WEEKS, Math.max(MIN_WEEKS, fit));
}

/**
 * Weeks covering the range, newest last. "last30" is the last 30 days and
 * "today" a single cell; "all" is `weeks` whole weeks ending with the current
 * one; a custom range spans its own first to last day, never past `today`.
 */
export function buildHeatmap(
  calendar: readonly StatisticsDay[],
  range: StatisticsRange,
  today: string,
  weeks: number = MAX_WEEKS,
): HeatmapWeek[] {
  const todayDate = parseIso(today);
  const end =
    isCustomRange(range) && parseIso(range.to) < todayDate
      ? parseIso(range.to)
      : todayDate;
  const minutesByDate = new Map(calendar.map((d) => [d.date, d.minutes]));
  const maxMinutes = Math.max(0, ...calendar.map((d) => d.minutes));

  const start = rangeStart(range, end, weeks);

  const gridStart = addDays(start, -weekdayIndex(start));
  const grid: HeatmapWeek[] = [];
  for (
    let cursor = gridStart;
    cursor <= end;
    cursor = addDays(cursor, DAYS_PER_WEEK)
  ) {
    grid.push(
      Array.from({ length: DAYS_PER_WEEK }, (_, offset) => {
        const day = addDays(cursor, offset);
        if (day < start || day > end) return null;
        const date = toIso(day);
        const minutes = minutesByDate.get(date) ?? 0;
        return { date, minutes, level: heatmapLevel(minutes, maxMinutes) };
      }),
    );
  }
  return grid;
}

export type MonthMark = { column: number; span: number; date: string };

/** A month at either edge gets no label below this many week columns: its name would not fit. */
const MIN_LABELED_COLUMNS = 2;

/**
 * The first week column of each calendar month and the columns it spans, for
 * labels above the grid. The oldest and the newest month are skipped when
 * they are too narrow for their name.
 */
export function monthMarks(grid: readonly HeatmapWeek[]): MonthMark[] {
  const starts: { column: number; date: string }[] = [];
  let previousMonth = "";
  grid.forEach((week, column) => {
    const first = week.find((cell) => cell !== null);
    if (!first) return;
    const month = first.date.slice(0, 7);
    if (month !== previousMonth) starts.push({ column, date: first.date });
    previousMonth = month;
  });
  const marks = starts.map((start, index) => ({
    ...start,
    span: (starts[index + 1]?.column ?? grid.length) - start.column,
  }));
  if (marks.length < 2) return marks;
  const lastIndex = marks.length - 1;
  return marks.filter(
    (mark, index) =>
      mark.span >= MIN_LABELED_COLUMNS || (index !== 0 && index !== lastIndex),
  );
}
