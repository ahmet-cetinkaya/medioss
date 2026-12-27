/**
 * One batch of a list (spec 0017, contracts/list-api.md): `{items, next}`,
 * and the next batch is asked for with the `List-Cursor` request header.
 */

import type { ApiAction } from "./api-error";
import { request } from "./request";

export type Page<T> = {
  items: T[];
  next: string | null;
  /** Count of the whole list, on the lists that announce one. */
  total?: number;
};

/** What tells two items of a list apart. */
export type KeyOf<T> = (item: T) => string | number;

export type BatchRequest = {
  action?: ApiAction;
  /** Batch size; the server's default when absent. */
  limit?: number;
};

export const CONTINUATION_HEADER = "List-Cursor";
/** The largest batch the server gives. */
export const MAX_BATCH = 100;

export const keyById: KeyOf<{ id: number }> = (item) => item.id;

function withLimit(url: string, limit: number | undefined): string {
  if (limit === undefined) return url;
  return `${url}${url.includes("?") ? "&" : "?"}limit=${limit}`;
}

export function fetchPage<T>(
  url: string,
  next: string | null,
  { action, limit }: BatchRequest = {},
): Promise<Page<T>> {
  const headers: Record<string, string> = {};
  if (next !== null) headers[CONTINUATION_HEADER] = next;
  return request<Page<T>>(withLimit(url, limit), { headers }, { action });
}

/** Follows one list batch by batch and keeps each item once. */
export class BatchCollector<T> {
  readonly items: T[] = [];
  next: string | null = null;
  total: number | undefined = undefined;
  private readonly keys = new Set<string | number>();
  private readonly continuations = new Set<string>();

  constructor(private readonly keyOf: KeyOf<T>) {}

  /**
   * Adds a batch and returns its new items (FR-035). Throws when the batch
   * brings nothing new and points where the list has already been: a proxy
   * that drops the header answers with the first batch for ever.
   */
  take(page: Page<T>): T[] {
    const added = page.items.filter((item) => {
      const key = this.keyOf(item);
      if (this.keys.has(key)) return false;
      this.keys.add(key);
      return true;
    });
    if (page.next !== null) {
      if (added.length === 0 && this.continuations.has(page.next))
        throw new Error("the list does not move on");
      this.continuations.add(page.next);
    }
    this.items.push(...added);
    this.next = page.next;
    this.total = page.total;
    return added;
  }
}

/** Every item of a list, for choice lists (FR-018). Never a short list: a
 *  failure part way rejects. */
export async function fetchAll<T extends { id: number }>(
  url: string,
  action?: ApiAction,
  /** For fields a list sends beside its items. */
  onPage?: (page: Page<T>) => void,
): Promise<T[]> {
  const collector = new BatchCollector<T>(keyById);
  do {
    const page = await fetchPage<T>(url, collector.next, {
      action,
      limit: MAX_BATCH,
    });
    onPage?.(page);
    collector.take(page);
  } while (collector.next !== null);
  return collector.items;
}
