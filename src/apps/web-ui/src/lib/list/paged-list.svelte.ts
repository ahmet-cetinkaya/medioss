/**
 * The loaded part of one list and how it grows (spec 0017). Screens show
 * `status` and `items`; `LoadMore` drives `loadMore()`.
 */

import {
  BatchCollector,
  fetchPage,
  keyById,
  MAX_BATCH,
  type KeyOf,
  type Page,
} from "../api/page";
import type { ApiAction } from "../api/api-error";
import { reasonOf } from "../api/failure";
import type { ServerReason } from "../api/server-reason";

export type ListStatus = "loading" | "error" | "empty" | "ready";

export type PagedListOptions<T> = {
  action?: ApiAction;
  /** Batch size; the server's default when absent. */
  limit?: number;
  keyOf?: KeyOf<T>;
};

export class PagedList<T> {
  items = $state<T[]>([]);
  next = $state<string | null>(null);
  loading = $state(false);
  /** Why the last request failed; the loaded part stays usable. */
  failure = $state<ServerReason | null>(null);
  total = $state<number | undefined>(undefined);
  private loaded = $state(false);

  private url = "";
  private collector: BatchCollector<T>;
  /** A failed reload left the loaded part out of date. */
  private stale = false;
  /** Answers of an earlier choice carry an older number (FR-011). */
  private generation = 0;
  private readonly keyOf: KeyOf<T>;

  constructor(private readonly options: PagedListOptions<T> = {}) {
    this.keyOf = options.keyOf ?? (keyById as KeyOf<T>);
    this.collector = new BatchCollector(this.keyOf);
  }

  get status(): ListStatus {
    if (!this.loaded) return this.failure ? "error" : "loading";
    if (this.items.length > 0 || this.next !== null) return "ready";
    // Nothing to show and the last read failed: an item may exist by now.
    return this.failure ? "error" : "empty";
  }

  /** Starts the list at `url` over from its first batch. */
  async start(url: string): Promise<void> {
    this.url = url;
    this.generation += 1;
    this.collector = new BatchCollector(this.keyOf);
    this.items = [];
    this.next = null;
    this.total = undefined;
    this.failure = null;
    this.loaded = false;
    this.stale = false;
    await this.request(null);
  }

  /** Takes a first batch that arrived inside another answer. */
  seed(url: string, page: Page<T>): void {
    this.url = url;
    this.generation += 1;
    this.collector = new BatchCollector(this.keyOf);
    this.collector.take(page);
    this.loading = false;
    this.failure = null;
    this.loaded = true;
    this.stale = false;
    this.show(this.collector);
  }

  /** The next batch, or what failed before: the first batch or a reload.
   *  Returns how many items the next batch added, `null` otherwise. */
  async loadMore(): Promise<number | null> {
    if (this.loading) return null;
    if (this.stale) {
      await this.reload();
      return null;
    }
    if (this.loaded && this.next === null) return null;
    return this.request(this.next);
  }

  /** Reads the loaded part again after a change, without shrinking it first
   *  (FR-032). A complete list is read to its end again, so that an item added
   *  to it does not push another one out. `further` reads that many more than
   *  are loaded now, for an item that was added or moved past the end. */
  async reload(further = 0): Promise<void> {
    const wasComplete = this.loaded && this.next === null;
    const wanted = this.items.length && this.items.length + further;
    const generation = ++this.generation;
    const fresh = new BatchCollector(this.keyOf);
    this.loading = true;
    // A failure shown below the loaded part stays until the answer is there:
    // taking it away would remove Try again while it has focus (FR-009).
    if (!this.loaded) this.failure = null;
    try {
      do {
        const page = await fetchPage<T>(this.url, fresh.next, {
          action: this.options.action,
          limit: wasComplete
            ? MAX_BATCH
            : this.reloadLimit(wanted, fresh.items.length),
        });
        if (generation !== this.generation) return;
        fresh.take(page);
      } while (
        fresh.next !== null &&
        (wasComplete || fresh.items.length < wanted)
      );
      this.collector = fresh;
      this.loaded = true;
      this.stale = false;
      this.failure = null;
      this.show(fresh);
    } catch (error) {
      if (generation !== this.generation) return;
      this.failure = reasonOf(error);
      this.stale = true;
    } finally {
      if (generation === this.generation) this.loading = false;
    }
  }

  /** How many items to ask for while reading `wanted` of them again. */
  private reloadLimit(wanted: number, read: number): number | undefined {
    if (wanted === 0) return this.options.limit;
    return Math.min(MAX_BATCH, Math.max(1, wanted - read));
  }

  private async request(next: string | null): Promise<number | null> {
    const generation = this.generation;
    this.loading = true;
    this.failure = null;
    try {
      const page = await fetchPage<T>(this.url, next, {
        action: this.options.action,
        limit: this.options.limit,
      });
      if (generation !== this.generation) return null;
      const added = this.collector.take(page);
      this.loaded = true;
      this.show(this.collector);
      return added.length;
    } catch (error) {
      if (generation === this.generation) this.failure = reasonOf(error);
      return null;
    } finally {
      if (generation === this.generation) this.loading = false;
    }
  }

  private show(collector: BatchCollector<T>): void {
    this.items = [...collector.items];
    this.next = collector.next;
    this.total = collector.total;
  }
}
