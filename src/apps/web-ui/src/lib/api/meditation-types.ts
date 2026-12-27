import type { DateRangeValue } from "./date-range";

/** The home-program summary the meditation detail response carries: the
 * Player borrows the cover and links to the program by title. */
export interface ProgramSummary {
  id: number;
  title: string;
  has_cover: boolean;
}

/** A program a favorite belongs to, named on the favorites list. */
export interface ProgramLabel {
  id: number;
  title: string;
}

export interface Meditation {
  id: number;
  name: string;
  content_type: string;
  size_bytes: number;
  duration_ms: number;
  created_at: string;
  completed: boolean;
  progress_percent: number;
  favorite: boolean;
  program_id?: number;
  program_has_cover?: boolean;
  program?: ProgramSummary | null;
  /** Every program the meditation belongs to; only the favorites list sends it. */
  programs?: ProgramLabel[];
  description: string | null;
  /** The meditation's tags; the library list and program members send it. */
  tags?: TagLabel[];
}

/** A tag as a Library card or filter shows it. */
export interface TagLabel {
  id: number;
  name: string;
}

/** A tag in the admin list, with the meditations that carry it. */
export interface AdminTag extends TagLabel {
  meditation_count: number;
}

/** The three fixed length bands of the Library filter (spec 0014). */

export interface Category {
  id: number;
  name: string;
}

/** A category with the number of programs in it. */
export interface CountedCategory extends Category {
  program_count: number;
}

/** Where the caller stands in a program. */
export type ProgramState = "completed" | "in-progress" | "not-started";

export interface Program {
  id: number;
  title: string;
  description: string | null;
  has_cover: boolean;
  category_id: number | null;
  created_at: string;
  progress: number;
  favorite: boolean;
}

/** What a program's main button does; decided by the server from every member. */
export type PrimaryAction =
  | { kind: "start" | "continue" | "play_again"; meditation_id: number }
  | { kind: "unavailable"; meditation_id: null };

export interface ProgramDetail extends Program {
  primary_action: PrimaryAction;
}

export type MoveDirection = "up" | "down";

export interface Note {
  id: number;
  text: string;
  created_at: string;
  updated_at: string;
}

export interface PlaybackState {
  position_ms: number;
  completed: boolean;
}

export type StatisticsPreset = "today" | "last30" | "all";
export type StatisticsRange = DateRangeValue<StatisticsPreset>;

export interface StatisticsDay {
  date: string;
  minutes: number;
}

export interface UserStatistics {
  /** The preset name, or "custom" for a from/to request. */
  range: StatisticsPreset | "custom";
  total_minutes: number;
  total_days: number;
  current_streak: number;
  longest_streak: number;
  calendar: StatisticsDay[];
}

export interface ContinueProgram {
  program: Program;
  meditation_id: number;
  /** null when the meditation could not be read. */
  meditation_name: string | null;
}

export interface RecentProgram {
  program: Program;
  last_touched_at: string;
}
