/** What the header search reads and writes; the Library query and the
 *  Articles query both satisfy it. */
export interface HeaderSearchSource {
  /** The active query, trimmed; "" means no search. */
  readonly query: string;
  submit: (query: string) => void;
  /** Starts following the address; returns the matching disconnect. */
  connect: () => () => void;
}

/** A screen's own header search: its source and its translated label. */
export interface HeaderSearchConfig {
  source: HeaderSearchSource;
  label: string;
}
