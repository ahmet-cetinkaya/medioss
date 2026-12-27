# List API (breaking change)

Every operation below that returned an array now returns `{"items": [...], "next": "<continuation>" | null}`. Nothing but the web interface reads these (A7).

## Rules for every list

- `limit` query parameter: 1..100, default 50. Outside that: `400`.
- `List-Cursor` request header: the `next` of the previous answer. Unreadable: `400`. It never widens what the caller may see (FR-005).
- Sign-in, role, ownership and filters apply to every batch.

## Meditation (`/api/meditation`)

| Operation | Parameters | Extra answer fields | Serves |
| --- | --- | --- | --- |
| `GET /programs` | `state`, `category` (id or `none`), `q`, `order=category`, `not_containing=<meditation id>` |  | FR-001, FR-021, FR-022, FR-029, FR-033 |
| `GET /programs/groups` | `state`; `limit` counts rows (default 6); `row_limit` (default 12) | items are `{category, programs: {items, next}}` | FR-019, FR-020 |
| `GET /programs/favorites` |  |  | FR-001 |
| `GET /categories` |  | each item `program_count`; `uncategorized_count` | FR-030, PB-12 |
| `GET /library` | `q`, `tag`, `unassigned=true`, `not_in_program=<id>` | `total` | FR-022, FR-023, FR-029 |
| `GET /library/tags`, `GET /tags` |  |  | FR-018 |
| `GET /favorites` |  |  | FR-001 |
| `GET /programs/{id}` |  | `primary_action: {kind, meditation_id}` | FR-024, FR-031 |
| `GET /continue` |  | `meditation_name` | FR-024 |
| `GET /programs/{id}/members` |  | `total`; each item `tags` | FR-001, FR-030 |
| `POST /programs/{id}/members/{meditation_id}/move` | body `{"direction": "up"\|"down", "neighbor_id": <id>\|null}`; `204`, or `409` with a reason |  | FR-028 |
| `PUT /programs/{id}/meditations/order` | **removed** |  |  |
| `GET /{id}/notes` |  |  | FR-001 |
| `GET /recent-programs` | `limit` now 1..100, default 50; stays an array without a continuation (the one exception to the batch shape) |  | FR-001 |

## Soundscape (`/api/soundscape`)

| Operation | Parameters | Extra answer fields | Serves |
| --- | --- | --- | --- |
| `GET /sounds` | `category`, `id` (repeatable, up to 100); order: category, then name | `total` | FR-025, FR-033 |
| `GET /categories` |  | each item `sound_count` | FR-030 |
| `GET /mixes` |  | `total` | FR-001 |
| `GET /mixes/{id}` | unchanged |  | FR-026 |

## Articles, identity, mood

| Operation | Parameters | Extra answer fields | Serves |
| --- | --- | --- | --- |
| `GET /api/articles/articles` | `category_id`, `search`, `favorite`, `order=category` |  | FR-022, FR-033 |
| `GET /api/articles/groups` | as `/programs/groups` |  | FR-019, FR-020 |
| `GET /api/articles/categories` |  | `article_count` (present today) | FR-018, FR-030 |
| `GET /api/identity/users` |  |  | FR-001 |
| `GET /api/mood`, `GET /api/timeline` | unchanged (`limit`, `cursor`) |  | FR-006 |
