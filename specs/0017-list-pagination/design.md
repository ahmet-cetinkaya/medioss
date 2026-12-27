# Design 0017 — List pagination

## Approach

The server answers every growing list with one batch and a continuation. The continuation is the sort key of the last item returned, so the next batch is "everything after this key", whatever was added or removed meanwhile. The web interface gets one list holder and one _Load more_ component that all screens use. Screens that need something from the whole list (main program action, counts, exclusions, search, filters) get it from the server instead of reading the list.

## Affected areas

- `src/kernel/src/page/` — `PageLimit`, `Page<T>` and the continuation codec (new, standard library only).
- `src/shared/name-order` — "first item after a key" for sorted lists, used by `infrastructure` crates only.
- `src/modules/{meditation,soundscape,articles,identity}` — bounded queries, continuation handling, new filters.
- `src/apps/web-ui/src/lib/{api,list,components/content,screens}` — batches, list holder, _Load more_, screens.
- `src/apps/web-ui/e2e/{perf,seed,support,core,a11y}` — scripts and tests that read whole lists.
- `docs/ARCHITECTURE.md`, `CHANGELOG.md`.

## Decisions

### DD-1 — What is a continuation?

- **Decision:** the sort key of the last item returned (name and id; category and name and id for grouped order; time and id; position and id), hex-encoded. See [ADR 0001](../../docs/adr/0001-list-continuation.md).
- **Rationale:** FR-003 and FR-004 hold when items are added, removed or renamed, including the last loaded one.
- **Alternatives considered:** offset (skips or repeats on change, breaks FR-004); id of the last item (position is lost when it is deleted or renamed).

### DD-2 — How does the continuation travel?

- **Decision:** request header `List-Cursor`; response field `next` (`null` at the end). Mood and timeline keep their present `cursor` parameter, which holds only time and id.
- **Rationale:** a key holds names, email addresses or mix names. A query string lands in proxy access logs; a custom header does not by default (spec 0015, FR-015).
- **Alternatives considered:** query parameter (leaks into logs); sealing each key (new crypto surface for no gain).

### DD-3 — Where is a name-ordered list cut?

- **Decision:** for name and category order the repository takes the key, reads and sorts the whole list, and returns it with the index of the first item after the key. The application filters (counting every match for `total`) and takes one batch from that index. Users, notes and program members are cut in SQL. Articles are ordered by their repository (newest first in SQL, category order in Rust) and cut in the application after the favorites filter.
- **Rationale:** SQLite has no Turkish collation and mix names are sealed, and `name-order` and `data-protection` are allowed in `infrastructure` crates only (`check-boundaries.sh`). A8 allows reading more than is returned.
- **Alternatives considered:** a stored sort-key column (migration and re-keying of sealed names; not needed at these sizes, SC-013 is measured); `name-order` in application crates (breaks the boundary rule of `docs/ARCHITECTURE.md`).

### DD-4 — How do grouped overviews load?

- **Decision:** one `groups` request returns a batch of category rows, each with its first items and its own `next`. A row continues through the plain list with `category`.
- **Rationale:** only the server knows which categories have a match for a progress state (PB-2, FR-019), and one request replaces one per row.
- **Alternatives considered:** one request per category (needs counts per state on the client, many requests).

### DD-5 — How are progress states computed?

- **Decision:** one read of all memberships and one of the caller's completed meditations per request, combined in memory.
- **Rationale:** filtering by state needs the progress of every program; today's per-program loop costs one query per member and would miss SC-013.

### DD-6 — How do choice lists and other whole-list needs work?

- **Decision:** the interface follows `next` to the end (`fetchAll`) for choice lists (FR-018) and for a random mix (FR-027). A failure part way is an error of that list, never a short list.
- **Rationale:** A4; no extra endpoint. `fetchAll` stops with an error when `next` repeats and nothing new arrives.

### DD-7 — How does automatic loading find the end?

- **Decision:** an `IntersectionObserver` whose `root` is the nearest scrolling ancestor, with a margin of one visible length. Each screen says whether its list may load by itself (FR-016).
- **Rationale:** on wide screens the shell's content pane scrolls, not the window (`app-shell.svelte`), and a margin applies only to the observer's root.
- **Alternatives considered:** scroll listeners (more code, more work per frame).

### DD-8 — How is a program reordered?

- **Decision:** `move` one meditation up or down, naming the neighbor the admin saw; the server checks and swaps in one transaction, and answers 409 otherwise. The whole-order `PUT` is removed. The two stored positions are exchanged; equal positions are renumbered first. After every move, also a refused one, the client reads the loaded part again.
- **Rationale:** FR-028; the client no longer holds the whole order.
