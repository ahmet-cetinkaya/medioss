# HTTP API contract — Spec 0010 Articles

Written during planning (`/ac:plan`), 2026-11-16. JSON over the existing session-cookie auth; every state-changing route requires an admin actor and passes the browser-origin check (`ensure_browser_origin`), matching soundscape categories.

Base path: `/api/articles`. Errors use the existing error-mapping shapes (400 validation, 401 no session, 403 non-admin, 404 absent/foreign id, 409 duplicate/in-use, 413 oversize, 415 unknown kind, 507 disk preflight).

## Categories

| Operation | Route | Auth | FR |
| --- | --- | --- | --- |
| List categories (with article counts) | `GET /api/articles/categories` | signed-in | FR-010 area |
| Create category | `POST /api/articles/categories` `{ "name": string }` | admin | FR-001, FR-002 |
| Rename category | `PUT /api/articles/categories/{id}` `{ "name": string }` | admin | FR-002, FR-016 area |
| Delete category | `DELETE /api/articles/categories/{id}` | admin | FR-003 |

- Create/rename: `name` non-empty, ≤ 80 chars, case-insensitively unique (transactional pre-check, typed error — no SQLite string matching, no slug column) → `201`/`200` with `{ id, name, articleCount }`; duplicate → `409 { "error": { "code": "duplicate_category", ... } }`.
- Delete: `409 { "code": "category_in_use" }` while articles reference it; `204` when empty.

## Articles

| Operation | Route | Auth | FR |
| --- | --- | --- | --- |
| List articles | `GET /api/articles/articles?categoryId=&search=` | signed-in | FR-010, US6 |
| Article detail | `GET /api/articles/articles/{id}` | signed-in | FR-011 |
| Create article | `POST /api/articles/articles` | admin | FR-005, FR-008, FR-009 |
| Update article | `PUT /api/articles/articles/{id}` | admin | FR-016, FR-018 |
| Delete article | `DELETE /api/articles/articles/{id}` | admin | FR-017 |
| Today's article | `GET /api/articles/daily-article` | signed-in | FR-019 |
| Favorite / unfavorite | `PUT` / `DELETE /api/articles/articles/{id}/favorite` | signed-in | spec 0016 FR-007 |

- List item shape: `{ id, title, description, categoryId, categoryName, coverMediaId?, createdAt, updatedAt }`, newest first.
- Detail shape: list fields plus `body` (raw markdown) and `media: [{ id, kind, contentType, byteSize }]` for every embed the body references plus the cover; unknown `media://` ids in the body are reported in the detail as `brokenMediaIds: string[]` so the UI can render a placeholder (FR-015 adjacency).
- `description` is plain text, trimmed, at most 300 characters, optional on create and update (omitted means empty); a longer one → 400 with a field error. The list also carries `excerpt`, the start of the body, which clients show when `description` is empty.
- Create/update body: `{ title, description?, categoryId, coverMediaId?, body }`; validation (incl. a `media://` id or cover id that is unknown or claimed by another article) → 400 with field errors; unknown category → 404; saving claims the referenced media article-scoped and deletes this article's now-unreferenced media (FR-018).
- Delete → `204`; all media rows and blobs removed, and the article's favorites.
- Spec 0016 adds `favorite: boolean` to the list item and detail shapes and the `favorite=true` list filter (additive).
- Today's article → `200` with one item in the list item shape (no body), or `204` when there are no articles. The pick changes at UTC midnight.

## Media

| Operation | Route | Auth | FR |
| --- | --- | --- | --- |
| Upload media | `POST /api/articles/media` multipart `file` + `kind=image\|audio\|video` | admin | FR-006, FR-007 |
| Read media | `GET /api/articles/media/{id}` | signed-in | FR-012, FR-014 |
| Delete orphan upload | `DELETE /api/articles/media/{id}` (only while unclaimed) | admin | FR-018 support |

- Upload response: `201 { id, kind, contentType, byteSize }`. Oversize → `413`; sniffed kind mismatch or unsupported → `415`; disk preflight → `507` (before reading the body, as PR #99 established).
- Read: streams bytes with `Accept-Ranges: bytes`, single-range `206`/`416` via shared `http-range`; content type from the stored sniffed value. `nosniff` and `no-cache` come from the existing global response-header layers (router.rs) — no new code needed. Media is never a static file.
