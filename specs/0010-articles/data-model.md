# Data model — Spec 0010 Articles

Written during planning (`/ac:plan`), 2026-11-16. Storage: SQLite via SeaORM, articles module owns its tables and its `articles_migrations` ledger. Types are conceptual; column naming follows the existing module migrations. **Ids are `i64` SQLite rowids (repo convention: every existing module uses integer ids; the `uuid` crate is not a workspace dependency) — `media://<id>` embeds carry the integer id.**

## ArticleCategory

Admin-created grouping; flat, holds articles (FR-001..FR-004).

| Field | Type | Constraints |
| --- | --- | --- |
| id | UUID | primary key |
| name | TEXT | non-empty, max 80 chars (`chars().count()`), `UNIQUE COLLATE NOCASE` (FR-002) |
| created_at | timestamp | set on create |

- **Uniqueness:** duplicate detection is a transactional pre-check (`SELECT ... WHERE name = ? COLLATE NOCASE` inside the insert/rename transaction), then a typed `DuplicateCategory` application error → HTTP 409 (FR-002). No `UNIQUE constraint failed` string matching, and no derived `slug` column: slugification strips non-ASCII, so two distinct Turkish names could collide on slug and be falsely rejected as duplicates (spec edge case: non-Latin names must be storable).
- **Delete guard:** deletion is refused while any article references the category (typed `CategoryInUse` → 409), as soundscape does (FR-003).
- No hierarchy, no ordering field (spec Out of scope).

## Article

One published item (FR-005..FR-011, FR-016..FR-017).

| Field | Type | Constraints |
| --- | --- | --- |
| id | UUID | primary key |
| title | TEXT | non-empty, max 200 chars (FR-005) |
| category_id | UUID | not null, references ArticleCategory.id within-module (no cross-module FK) |
| cover_media_id | UUID | nullable, references ArticleMedia.id (FR-005 optional cover) |
| body | TEXT | raw markdown, may be empty or media-only (FR-008) |
| created_at | timestamp | set on create; list ordering key, newest first (FR-010) |
| updated_at | timestamp | set on every save (FR-016) |

- **Validation:** title non-empty ≤ 200 chars (`.chars().count()`, so multi-byte titles use the full cap); category must exist at save time (else typed `CategoryNotFound` → 404); body unlimited length (SQLite TEXT).
- **Lifecycle:** created visible (no draft state, FR-009) → edited (last save wins whole-article, per spec edge case) → deleted (hard delete; cover + body media deleted with it, FR-017).
- **Search:** title substring, ASCII case-insensitive (SQLite `LIKE` folds ASCII only; Turkish i/İ does not fold — the spec asks only "title contains the fragment"), computed in the list query (pagination out of scope).

## ArticleMedia

One uploaded blob (cover or body embed) (FR-006..FR-007, FR-012, FR-018).

| Field | Type | Constraints |
| --- | --- | --- |
| id | UUID | primary key; the id used in `media://<id>` embeds |
| article_id | UUID | nullable until the article is first saved; references Article.id |
| kind | enum | `image` \| `audio` \| `video` (stored as TEXT) |
| storage_key | TEXT | key under `media/articles/` returned by the media store |
| content_type | TEXT | sniffed MIME type (`image/webp` after normalization for images) |
| byte_size | INTEGER | size after any normalization |
| created_at | timestamp | set on upload |

- **Accepted kinds:** image JPEG/PNG/WebP (normalized to WebP, max 2048 px, 5 MiB output); audio MP3 (`audio/mpeg`), Ogg Opus/Vorbis (`audio/ogg`), WAV (`audio/wav`), FLAC (`audio/flac`); video MP4 (`video/mp4`), WebM (`video/webm`). Anything else is rejected before storage (FR-007).
- **Size limits:** images ≤ 10 MiB input; audio ≤ 100 MiB (matches soundscape sound default); video ≤ 500 MiB. All under the global 10 GiB multipart ceiling with the 1 MiB overhead allowance.
- **Upload flow:** staged temp file (disk preflight 507) → sniff first 64 KiB → images normalized, audio/video byte-for-byte → `move_in` to `media/articles/` → row created with `article_id` null.
- **Claim and cleanup on save (article-scoped, never global):** saving an article (create or update) validates that every `media://` id in the body and the cover id is either unclaimed or already owned by _this_ article; a foreign or unknown id is a validation error (a pasted id from another article must not silently transfer ownership or break that article's later save). The save then sets `article_id` on the referenced set and deletes only _this article's_ rows that fell outside the referenced set (body ids ∪ cover id) — so a removed embed's media and a replaced cover are both deleted (FR-018), while another admin's concurrent upload to a different article is never touched. There is no session concept; uploads that are never saved are handled by the TTL sweep below.
- **TTL sweep for abandoned uploads:** at startup, delete unclaimed rows (and their blobs) older than 24 hours. An abandoned editor (closed browser, navigate-away) otherwise leaks rows plus blobs — up to 500 MiB per video. The sweep runs in web-api wiring, reuses the delete path, and is idempotent.
- **Deletion:** media rows and blobs are deleted when their article is deleted (FR-017); an embed removed from a saved body has its media deleted on the next save (FR-018).
- **No user id:** admin-owned content; nothing to purge in `user_deletion.rs` (explorer finding; identity-only purge unaffected).

## Serving

Media is served only through authenticated article routes (FR-014): `GET /api/articles/media/{id}` resolves kind → content type, with byte-range support for audio/video via the shared `http-range` crate (pattern: soundscape `sounds_audio.rs`). Cover and body media use the same route; the browser sees one origin-relative URL per embed.
