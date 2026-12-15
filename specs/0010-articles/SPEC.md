---
title: Articles
id: 0010-articles
status: shipped
capability: articles
created: 2026-11-16
plan: .agents/work/articles-module/plan.md
supersedes:
---

# Spec 0010 — Articles

## Intent

Administrators publish reading material in the app: they organize it into categories they create, and write each article with a title, an optional cover image, and a body composed in a markdown editor. A body mixes text with embedded images, audio, and video, so a single article can read like an illustrated essay, a guided narration, or a short video piece. Every signed-in user can browse articles by category and read them with the embedded media playing inline. The capability mirrors the meditation library's admin-authored, user-consumed model and changes no existing capability.

## Terminology

- **Article** — one published item. Called "content" or "article" in early discussion; this spec uses **article** everywhere.
- **Category** — an administrator-created grouping that holds articles. No hierarchy: a category is a flat list of articles.
- **Body** — the article content authored in the markdown editor: markdown text plus embedded media (image, audio, video).
- **Cover** — the optional image shown with the article in lists and at the top of the reading view.

## User Stories

### US1 — Manage categories (Priority: P1)

As an administrator, I want to create, rename, and delete categories for articles, so that published material is organized into groups that match what I publish.

Priority reason: categories are the organizing structure every other story depends on.

**Independent test:** an administrator can create a category, rename it, and see the new name immediately; deleting a category that still holds an article is refused, and after that article is deleted the category deletion succeeds; a non-admin cannot reach any category management action.

- **Given** an administrator creates a category with a unique name, **when** they save, **then** the category appears in the category list, empty.
- **Given** an administrator renames a category, **when** they save, **then** the category keeps its articles and shows the new name to readers.
- **Given** an administrator tries to delete a category that still holds articles, **when** they confirm, **then** deletion is refused with a clear message and nothing is removed.
- **Given** an administrator deletes an empty category, **when** they confirm, **then** the category disappears and no article is affected.

### US2 — Write an article (Priority: P1)

As an administrator, I want to create an article inside a category, with a title, an optional cover image, and a body I write in a markdown editor that also lets me embed images, audio, and video, so that one editing surface produces mixed-media reading material.

Priority reason: this is the capability's core act; without it nothing exists to read.

**Independent test:** an administrator creates an article whose body contains a text passage, one uploaded image, one uploaded audio file, and one uploaded video; after saving, opening the article shows the text with the image visible and the audio and video playable inline.

- **Given** an administrator opens a new article form, **when** they fill a title, pick a category, and write a text-only body, **then** the article saves and is readable.
- **Given** an administrator uploads an image, an audio file, and a video into the body while editing, **when** they save, **then** all three are stored with the article and render in the reading view.
- **Given** an administrator saves an article with an empty body, **when** the article is stored, **then** it is accepted and a media-only body (no text) is equally valid.
- **Given** an administrator uploads a file whose actual content does not match an accepted media kind, or that exceeds the upload limit, **when** the upload is validated, **then** it is rejected with a clear message and no partial media is stored.
- **Given** an administrator saves an article after removing a media embed from the body, **when** the save completes, **then** the removed media is no longer stored for that article.

### US3 — Edit and delete articles (Priority: P1)

As an administrator, I want to change any article's title, cover, category, or body, and to delete an article I no longer want, so that published material stays correct and current.

Priority reason: authoring without maintenance makes the library rot.

**Independent test:** an administrator edits an article's title, cover, category, and body; a reader opening the article afterwards sees the new values; deleting an article removes it from every list, and its media is gone.

- **Given** an administrator edits an article and saves, **when** a reader opens it, **then** the reader sees the updated title, cover, category, and body.
- **Given** an administrator moves an article to another category, **when** they save, **then** the article appears in the new category and no longer in the old one.
- **Given** an administrator confirms deletion of an article, **when** deletion succeeds, **then** the article disappears from all lists and direct reading, and its cover and body media are removed.

### US4 — Browse articles by category (Priority: P1)

As a signed-in user, I want to browse article categories and the articles inside them, so that I can find reading material that interests me without searching.

Priority reason: consumption is the point of publishing; the core loop closes only when a non-admin can read.

**Independent test:** with two categories holding articles, a regular signed-in user sees both categories, each listing its own articles newest first with covers; an empty category shows an empty state; a signed-out visitor cannot reach the article area.

- **Given** categories hold articles, **when** a signed-in user opens the article area, **then** categories are shown with their articles, each article with title and cover when present.
- **Given** a category holds several articles, **when** the user opens it, **then** its articles are listed newest first.
- **Given** a category holds no articles, **when** the user opens it, **then** an empty state explains there is nothing here yet.
- **Given** a visitor is not signed in, **when** they attempt to reach articles or article media, **then** access is refused.

### US5 — Read an article (Priority: P1)

As a signed-in user, I want to open an article and read it with images shown and audio and video playable where they appear in the text, so that the piece works as one continuous reading experience.

Priority reason: the reading view is the deliverable every authoring story serves.

**Independent test:** a regular signed-in user opens the mixed-media article from US2, sees title, category, and cover, reads the text, and can start playback of the embedded audio and the embedded video without leaving the page.

- **Given** an article contains an image embed, **when** the user reads it, **then** the image is displayed at that point in the body.
- **Given** an article contains an audio embed, **when** the user starts it, **then** playback begins inline with standard controls.
- **Given** an article contains a video embed, **when** the user starts it, **then** playback begins inline with standard controls.
- **Given** an article's body contains markup that would run script (for example a raw HTML script tag), **when** the article is rendered, **then** the script does not execute.

### US6 — Find articles (Priority: P2)

As a signed-in user, I want to search articles by title, so that I can return to a piece I remember without browsing every category.

Priority reason: valuable once the library grows; browsing covers first release.

**Independent test:** with articles "Sleep basics" and "Breathing primer", searching "sleep" lists only "Sleep basics"; a search with no match shows a no-results state.

- **Given** the user types a title fragment, **when** the search runs, **then** articles whose title contains the fragment are listed, across categories.
- **Given** the search matches nothing, **when** results are shown, **then** a clear no-results state appears offering a way back to browsing.

## Functional Requirements

EARS form; "administrator" and "signed-in user" refer to the existing role model.

### Categories

- **FR-001** When an administrator creates a category with a non-empty unique name, the system shall store it and show it in the category list.
- **FR-002** When a category name is empty or duplicates an existing category name, the system shall reject the change with a validation message and store nothing.
- **FR-003** When an administrator deletes a category that holds articles, the system shall refuse deletion with a clear message; when the category is empty, the system shall delete it.
- **FR-004** When a non-administrator attempts any category management action, the system shall refuse it.

### Authoring

- **FR-005** The system shall let an administrator create an article with a required non-empty title, a required category, an optional cover image, an optional plain-text description of at most 300 characters, and a body authored in a markdown editor.
- **FR-006** While editing, the system shall let the administrator embed uploaded images, audio, and video into the body at the editing position, and the markdown editor shall remain the preferred editing surface for all body content.
- **FR-007** When a body upload's actual content type is not an accepted image, audio, or video kind, or its size exceeds the upload limit, the system shall reject the upload with a clear message and store no partial media.
- **FR-008** The system shall accept an article whose body is empty or contains media but no text.
- **FR-009** When an administrator saves an article, the system shall store it as visible to signed-in users; this change includes no separate draft or publishing state.

### Reading and browsing

- **FR-010** The system shall list an article under exactly one category, newest first within the category, with its category chip, title, cover when present, and the description under the title (the start of the body when the article has no description). The overview shall show each category as one row of cards that scrolls sideways, with a "Show all" control on its heading that selects that category in the category dropdown; a chosen category, a search and the favorites view shall list the cards in a wrapping grid in normal page flow.
- **FR-011** When a signed-in user opens an article, the system shall show title, category chip, description when present, cover when present, and the rendered body.
- **FR-012** The system shall render image embeds as visible images and audio and video embeds as inline players with standard controls, at their positions in the body.
- **FR-013** When the rendered body contains markup that would execute script, the system shall render it without executing the script.
- **FR-014** The system shall make articles, categories, and article media (cover and body media) readable only by signed-in users, and shall refuse management actions to non-administrators.
- **FR-015** When an article list or category is empty, or a search returns nothing, the system shall show an empty state that explains the situation and offers a next action.

### Maintenance

- **FR-016** When an administrator edits an article's title, description, cover, category, or body and saves, the system shall apply the change to what every subsequent reader sees.
- **FR-017** When an administrator deletes an article, the system shall remove it from all lists and direct reading, and remove its cover and body media.
- **FR-018** When an article is saved with a media embed removed from its body, the system shall delete the media that embed referenced.

### Daily pick

- **FR-019** The system shall pick one article per calendar day (UTC), the same article for every signed-in user all day, by the same day rule as the daily meditation suggestion (articles in id order, one step per day); when there are no articles, the system shall return no pick.

## User Experience

A new signed-in area for articles appears in the application navigation (bilingual label per the existing UI catalog, for example "Articles" / "Yazılar"). It follows the Soft Glass design system like every other screen. The area has: a category list with articles, an article reading view, and administrator-only create, edit, and delete flows with confirmation for destructive actions. The editor screen provides a markdown editing surface for the body, cover image selection, category choice, and media upload with progress and failure feedback. List, reading, and empty states follow the existing component and accessibility conventions.

## Key Entities

- **Category** — name (unique), creation time; holds articles; flat, no hierarchy.
- **Article** — title, category (exactly one), optional cover image, body (markdown text plus embeds), creation and last-edit times, ordering by creation newest first.
- **Body media** — images, audio, and video uploaded while editing an article, owned by that article and removed with it.

## Success Criteria

- **SC-1** An administrator creates two categories and, in each, one article whose body mixes text with an embedded image, audio file, and video; a regular signed-in user finds both categories, opens each article, sees the images, and plays the audio and video inline.
- **SC-2** After an administrator edits an article's title, cover, and category, a reader who refreshes sees all three changes without any stale copy remaining in the old category.
- **SC-3** Deleting a category that holds an article is refused with a clear message; after the article is deleted, category deletion succeeds.
- **SC-4** An article whose body carries a script-bearing markup payload renders for readers without the script executing.
- **SC-5** An oversized or wrong-kind upload is rejected with a clear message, and no partial media from it remains stored after the failure.
- **SC-6** A signed-out visitor cannot list, read, or fetch media for any article.
- **SC-7** Calling the daily-article endpoint twice on the same day returns the identical article both times; on consecutive days the pick walks the articles in id order; with no articles it returns no content; a signed-out visitor is refused.

## Edge Cases

- Category created, then renamed to the name of another existing category: rejected (FR-002).
- Article body is only media, or only text, or empty: all valid (FR-008).
- Upload fails midway (oversize, wrong kind, connection drop): rejected, nothing partial stored (FR-007), and the editor keeps the author's unsaved text.
- Deleting an article while a reader has it open: the open view may finish rendering; every later navigation or refresh shows the article as gone.
- Very long titles and bodies, and titles with emoji or non-Latin scripts: stored and displayed without truncation loss; display truncation in lists is visual only.
- Markdown that includes raw HTML or script-bearing markup: sanitized at render (FR-013), never executed.
- Two administrators edit the same article concurrently: last save wins whole-article; no partial merge.

## Assumptions

- **A1** Only administrators author and manage articles and categories; every signed-in user reads. This mirrors the meditation library's model and is the strongest convention available.
- **A2** The canonical name is **article** (capability "articles"); "content" in early discussion names the same thing.
- **A3** No draft or scheduled publishing in this change: a saved article is visible (FR-009).
- **A4** An article belongs to exactly one category and the category is required at creation.
- **A5** The cover is optional; lists and reading views handle its absence.
- **A6** An article is written in one language, the author's choice; only the surrounding UI chrome follows the existing bilingual catalog. No per-locale article variants.
- **A7** Video is in scope at P1 priority even though the app handles no video today; how video is transcoded or delivered is the plan's decision.

## Out of Scope

- Draft, review, or scheduled publishing workflows.
- Comments, likes, reading progress, or any reader interaction beyond reading.
- Personal per-user articles; this capability is administrator-published material only.
- Multilingual article variants or per-locale bodies.
- Category hierarchy or tagging; categories are flat and single.
- Manual ordering, pinning, or featuring of articles.
- Export or import of articles through the data portability capability: articles are administrator data, not the reader's personal data.
- Pagination or performance targets for large libraries; lists show their contents plain in this change.
- Any change to existing capabilities (meditation, soundscape, mood tracker, identity, portability).

## Clarifications

_None yet._

## Amendment — daily article pick

Home's "Today's suggestion" card now offers an article next to the meditation (spec 0009 FR-026). FR-019 and SC-7 add the daily pick. It is an automatic rotation, not the manual featuring that Out of Scope excludes: no one chooses the article, and every article takes its turn.

## Amendment — favorite articles

Articles can be favorited per user and the list can show only favorites; the behavior and the contract are in spec 0016 (FR-006 to FR-011, US4, US5). FR-010 is unchanged: the favorites view keeps the newest-first order.
