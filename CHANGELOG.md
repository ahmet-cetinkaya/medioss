# Changelog

All notable changes to MediOSS are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versioning is semantic (`MAJOR.MINOR.PATCH`), and only stable tags publish a Docker image (`latest` tracks the last stable release).

## [Unreleased]

### Fixed

- **The server log says why a meditation request failed.** An `internal error` answer of the meditation routes, and an audio encoder that cannot run, now leave a log line with the cause. File paths are left out of the request lines.

### Changed

- **The note after a meditation is always a new one.** The field opens empty and closing the window adds what you wrote to the meditation's notes, so earlier thoughts stay. While it saves, the window shows it and stays open; if it cannot be saved, or no answer comes within ten seconds, the window says so and keeps your text.
- **BREAKING: the program and category lists of the server answer in batches.** `GET /api/meditation/programs` and `GET /api/meditation/categories` return `{"items": [...], "next": "<continuation>" | null}` instead of an array, with at most 50 items (`limit`, 1 to 100). Send `next` back in the `List-Cursor` request header for the following batch. A reverse proxy must pass that header on. The web interface is updated; scripts that read these lists directly need the same change.
- **The Library loads programs as you go.** The overview shows its first category rows and the first programs of each; further ones load as you scroll down or sideways, or with _Load more_. The dropdown choice is part of the page address, so Back and a reload keep it.
- **BREAKING: the library, tag and favorite lists answer in batches too.** `GET /api/meditation/library` returns `{"items": [...], "next": …, "total": <all matches>}` and takes `unassigned=true` or `not_in_program=<id>`; `GET /api/meditation/library/tags`, `/tags`, `/favorites` and `/programs/favorites` return `{"items": [...], "next": …}`. Program members now carry their `tags`.
- **Search results, favorites and the admin's meditations without a program load as you go**, and the dialog that adds a meditation to a program searches all of them.
- **Search treats the Turkish dotless ı as i**, so `isik` finds `Işık`.
- **Long programs and long lists of notes load as you go.** The program page, the player's notes and Admin → Meditations show the first meditations or notes and load the rest as you scroll, or with _Load more_. The program's main button and the Home continue card still look at the whole program, and after you finish a meditation the card moves on to the next unfinished one. Reordering moves one meditation one place; if someone else changed that spot meanwhile, nothing moves and a message says so.
- **Admin → Meditations loads programs in batches.** The audio upload and "Add to another program" search all programs instead of listing them in one long dropdown.
- **BREAKING: program meditations and notes answer in batches.** `GET /api/meditation/programs/{id}/members` returns `{"items": [...], "next": …, "total": <all meditations>}` and `GET /api/meditation/{id}/notes` returns `{"items": [...], "next": …}`. `PUT /api/meditation/programs/{id}/meditations/order` is removed: `POST /api/meditation/programs/{id}/members/{meditation_id}/move` moves one meditation one place and answers `409`, changing nothing, when the neighbor has changed. `GET /api/meditation/recent-programs` returns at most `limit` programs (1 to 100, default 50).

## [1.2.2] — 2026-12-25

### Changed

- **Lists load card-sized cover images.** The Library, Articles, Home and the admin lists ask for a small copy of each cover (`?size=card`, longer side 512 px) instead of the stored original, so the Articles overview downloads far less. The server makes the copy from the stored image on first request and keeps it in memory; no files change. Program, player and article pages still show the original.

### Fixed

- **Setting tags from a program's page no longer deletes the tags a meditation already had.** In Admin → Meditations, "Manage tags" opened from inside a program started with nothing ticked, and saving replaced the meditation's tags with only what you ticked then. This has been so since 1.2.0. The dialog now shows the current tags. Tags already lost this way are not restored by the update; they can only be read from a database backup taken before.
- **Playing or downloading audio no longer loads the whole file into memory.** Meditation streaming and downloads, and Soundscape sound downloads, are read from disk as they are sent, so memory use no longer grows with the file size or the number of seeks.

## [1.2.1] — 2026-12-18

### Security

- **The article sanitizer is updated.** DOMPurify 3.4.18 → 3.5.1 closes a published bypass of its template-expression handling (`SAFE_FOR_TEMPLATES`). MediOSS does not turn that option on, so no known attack reached article bodies; the update removes the doubt. A few other web UI packages are updated too. Together they close 11 of the 14 security advisories that `bun audit` listed for the web UI; the 3 left are moderate and sit in a build-time package that is not shipped in the binary.

## [1.2.0] — 2026-12-17

### Added

- **Home suggests an article of the day.** "Today's suggestion" now shows today's article below today's meditation; both picks are the same for everyone all day and move on at UTC midnight. The Continue card beside it uses the large cover card, so the two cards line up at the same height; on a phone they stack. With no articles, the article part shows its own empty state. New endpoint: `GET /api/articles/daily-article`. Works in English and Turkish.
- **Notes, mix names and avatars are encrypted at rest.** Mood notes, practice notes, Soundscape mix names and profile pictures are sealed (XChaCha20-Poly1305) with a key of their own for each member, and those keys are wrapped by a server key that you provide in `MEDIOSS_ENCRYPTION_KEY` or `MEDIOSS_ENCRYPTION_KEY_FILE`. The server does not start without it. On the first start it seals everything that is plain and wipes the plain copies from the database file and its journal. A copy of the database or a backup without the key shows no text. A note that cannot be opened shows "This note cannot be read" (English and Turkish) and is left out of an export. Deleting a member destroys their key. `medioss encrypt-data` and `medioss decrypt-data` convert in both directions on a stopped server. It does not protect against an administrator who resets a password, and losing the key makes the data unreadable for good: read _Encrypting stored user data_ in `docs/DEPLOYMENT.md` before you upgrade. The sealing and the conversion ship in one release, so there is no release that seals new data without the way back.
- **The Library filters by tag.** Pick any tags next to the search; the choice stays in the page address, so a reload keeps it. Admins create, rename and delete tags and set a meditation's tags (up to 10) under Admin → Meditations. Members see only tags in use on meditations they can list. Tag names that differ only in case, accents or spacing count as one. Tags belong to the instance, so they are not in the data export. Works in English and Turkish.
- **The article editor has a formatting toolbar.** Bold, italic, heading, link, bulleted list, quote and code buttons act on the selected text of the body, with shortcuts (Ctrl or Cmd with B, I, K, E; Ctrl+Alt+H; Ctrl+Shift+8 and 9), and a Preview button shows or hides the live preview. Works in English and Turkish.
- **Pages, scripts and JSON are sent compressed (gzip or brotli).** The Home page now transfers about 210 KB instead of about 660 KB on a first visit. Audio, video, fonts, images and ranged reads are not compressed. `MEDIOSS_COMPRESSION=off` turns it off when a reverse proxy already compresses.
- **`make perf` measures speed on a reference data set** (load, first content, API server time, playback, mixer response, startup and idle memory), and CI fails when the Home page grows past its size limits. `MEDIOSS_PERF_TIMING=1` adds a `Server-Timing` header to API responses for the measure; it is off by default. See `docs/PERFORMANCE.md`.
- **Pages are served with a Content-Security-Policy.** A page runs only scripts from its own origin and the inline scripts the UI build ships, and cannot be framed by another site; an injected script does nothing. Images may still load from `https:` addresses, so articles with linked images keep working, and inline styles are allowed. `MEDIOSS_CSP` is `enforced` (default), `report-only` or `off`. See `docs/DEPLOYMENT.md`.
- **Articles.** Admins write articles in Markdown under Admin → Articles, with categories, an optional cover image, and image, audio and video embeds uploaded from the editor (`![](media://<id>)`, live preview). Signed-in users read them under Articles, with category chips and title search. Bodies are sanitized before display. Media uploads are capped per type (image 10 MiB, audio 100 MiB, video 500 MiB); `MEDIOSS_MAX_ARTICLE_UPLOAD_BYTES` (default 500 MiB) can only lower those caps. Uploads that no saved article claims are removed after 24 hours (checked hourly), and on cancel or cover replacement in the editor.
- **Built-in sounds and their categories show Turkish titles when the interface is Turkish.** The titles live in the web UI (`builtin-titles.messages.ts`), keyed by the name the server stores, so the API and the database are unchanged. A sound you uploaded or renamed shows as stored.
- **Favorite programs.** Heart a program on its page to save it. The Library's Favorites filter now shows two sections, your favorite programs on top and your favorite meditations below, each with its own empty message. Both lists are in name order, in the Turkish alphabet. Works in English and Turkish.
- **Favorite articles.** Heart an article on its page to save it. The article category dropdown has a new "Favorites" choice right after "All"; it shows only your favorite articles, newest first, and works with the search. The choice stays in the page address. Works in English and Turkish.
- **A heart on favorites.** A favorited program, meditation or article shows a small heart at the top right of its card or row in the Library, on a Program page and in the Articles list.

### Changed

- **Categories are choices in the Library filter, and category headings offer "Show all".** The Library dropdown now lists every category that has programs next to the states and Favorites. Each category heading in the Library and in Articles has a "Show all" button that picks that category in the dropdown. Both pages show each category as one row that scrolls sideways; a chosen category lists its programs or articles in a wrapping grid, in normal page flow. In Articles a search or the Favorites view also lists the cards in a grid. Works in English and Turkish.
- **Articles have a description and a category chip.** An administrator can write a short description (up to 300 characters, optional) under Admin → Articles. It shows under the title on the article's card in the Articles list, on Home and in the article itself; an article without one shows the start of its text instead. The category is a chip on the bottom left of each card's cover, under the description in the Home pick, and above the description in the article. The article of the day on Home is now a compact pill like the meditation pick, no longer a large cover card, so the Continue card beside it is no longer stretched. New articles API field: `description` (also in the list, the detail and the daily pick). Works in English and Turkish.
- **The Articles list is grouped by category, with medium cards.** Each category has its heading and its articles as cards in one row that scrolls sideways, or in a wrapping grid once a category, a search or Favorites is chosen: the cover on top, and below it, on white, the title and a short plain-text excerpt of the article. A category with no article shows no heading. The article page is now full width, keeps its text in a centered column of limited width so lines stay readable on large screens, and has no Back to Articles button (Back in the browser works as before); an article that does not exist still offers a way back. Works in English and Turkish.
- **A program shows its category as a chip under its title.** The chip is in the details panel of the program page, and a program without a category shows none. Works in English and Turkish.
- **CI runs the core end-to-end browser suite** (sign-in, one flow per major screen, playback, admin dropdowns) after the accessibility scan, in the same job, and blocks a merge when a core flow fails. It runs on a fresh data directory, so it does not change what the scan reads. The retired, never-run `e2e/extended` suites and their two unused helpers are deleted.
- **Lists of names are sorted by name in the Turkish alphabet.** Meditations, programs, tags, categories (meditation, Soundscape and Articles), Soundscape sounds (inside their category) and your saved mixes are listed A to Z, with ç, ğ, ı, İ, ö, ş and ü where a Turkish reader looks for them, and a capital letter sorts with its small letter. Before, most lists were in the order they were added, and the Soundscape and Articles categories sorted Turkish letters after z. The order is the same in every interface language. Lists that follow a sequence or a date keep it: Articles (newest first), the sessions inside a program, favorites, recent programs, notes, history and mood entries. A mix whose name cannot be read is listed last.
- **The Articles search is limited to 200 characters, and the category is kept in the page address.** The search box stops at 200 characters and the server refuses a longer search (it matches titles, which are at most 200). A reload or the back button keeps the chosen category. The categories load once for the header and the list.
- **Every dropdown is now the same shadcn-svelte Select.** The Library, Soundscape and Mood filters and the category and program fields in Admin look and behave like the Articles dropdown, with arrow keys, type-ahead and Escape. The rule is in `CONTRIBUTING.md` and `docs/DESIGN_SYSTEM.md`.
- **Admin → Articles uses the same layout as Admin → Meditations.** Articles are cards grouped by category on the left; categories sit on the right, filter the cards when selected, and show their article counts. Edit and delete moved into each card's menu.
- **An article opens in a glass panel**, like the other detail screens.
- **The Articles list has its category dropdown and search in the header, like the Library.** The search is kept in the address (`?q=`), so back and forward follow it.
- **The Library length filter is removed.** It was added earlier in this cycle and never released. The tag filter stays.
- **Pages and API responses are never stored by the browser** (`Cache-Control: no-store`), so Back after sign-out cannot bring back a signed-in page. Files under `/_astro/` stay cached.
- **An accessibility scan (axe-core, WCAG 2.1 AA, English and Turkish) now runs on every screen in CI and blocks a merge on a critical or serious violation.** The results are in `docs/ACCESSIBILITY_AUDIT.md`. The weekly dependency audit also uses the pinned Rust toolchain.
- **The player no longer shows a round program cover while playing.** The cover is already the background.
- **The background mix keeps playing when the meditation ends**, through the completion dialog, so the session ends softly. It stops when that dialog closes (Continue, X, Escape or a click outside), and when you leave the player.

### Fixed

- **Formatting from the article toolbar can be undone.** Bold, italic, headings, links, lists, quotes and code now go into the editor's undo history, so Ctrl+Z (Cmd+Z on a Mac) takes them back.
- **Several wrong passwords for one address at the same moment no longer cause server errors.** The sign-in throttle read the failed-attempt count, raised it and wrote it back, so parallel wrong passwords could fail with a server error and be counted wrongly. They now take turns.
- **Saving a playback position twice at the same moment no longer fails.** When two saves of the same meditation's position arrived together, for example a pause and a closing page, the second one could end in a server error. Each save is now one atomic statement.
- **Program, Player and article pages are named and ordered for screen readers and keyboards.** The program title and the article title are now the page's main heading and the browser tab title (before, both said only "Program" or "Articles"). The Player's hidden "Now playing" heading no longer comes before the meditation name. On a wide screen the program's start card comes before its sessions, matching the Tab order. An article is a keyboard stop, so a long one scrolls with the keyboard, and the article title lines up with its text.
- **Every control shows a solid focus ring.** Sidebar links, Sign out, Support, the Player buttons and Start faded in from a half-transparent ring; the ring is now fully opaque the moment a control is focused.
- **Article tables are readable.** A table has padded cells, thin row and column lines and a bold header row, and wraps inside the page on a phone. The Articles list no longer shows raw table syntax in a card excerpt, and a lone "<" no longer cuts the rest of an excerpt line.
- **Phone fixes.** The bottom bar labels are 11 px and "Soundscape" is no longer split in the middle of the word; the search and category row on Articles and Library is a labeled region; a phone has a "Back to Articles" and a "Back to Library" control on an article and a program; the Player's skip numbers are 11 px and its Soundscape button uses the Soundscape icon of the menu. On a laptop-height window (up to 900 px) the whole sidebar fits without a scroll. An Articles card link is named by its title, with the excerpt as its description.
- **The Continue card on Home is named after the program it shows.** Its link name is now "Continue {program}: {next meditation}", so a voice-control user can say the title they see. Before, the name left the title out.
- **Home picks the article of the day with two small queries** (a count and one row) instead of loading and sorting every article, and the day comes from the server clock the meditation pick already uses.
- **The article toolbar's Italic button works on bold italic text.** With `***word***` selected, Italic leaves the bold pair behind, and Bold leaves the italic pair.
- **The first month name over the practice heatmap is hidden again when the window is resized**, not only when the grid is scrolled, so a cut name no longer shows after a resize.
- **A deleted member's notes and mix names are cleared when the server first seals your data.** A value that a request wrote just as the member was deleted could stay readable in the database file. It is now blanked; a value of a member who still exists is never blanked.
- **A missing script or style file is no longer cached for a year.** A request for an `/_astro/` file that does not exist now answers 404 with `no-store`, so a browser asks again after the next deploy.
- **The Categories heading in Admin → Meditations and Admin → Articles no longer breaks mid-word.** The Add category button moves below the heading when the panel is narrow. The Meditations heading is now translated in Turkish ("Kategoriler").
- **An unknown address shows a "Page not found" page** with a way back Home, in English or Turkish, instead of the browser's bare error page. The server still answers with status 404.
- **Pressing Play in the player by keyboard no longer drops focus to the page**, so Space pauses and Tab continues from the control you used.
- **The sticky day header on Mood no longer blurs the page when the system asks for reduced transparency.**
- **Statistics: the first month name above the practice heatmap is no longer cut off on a phone.** Month names stay beside the weekday column while the heatmap scrolls, and a first month too narrow for its name is not labelled.
- **The player no longer goes idle (big clock) while the Soundscape dialog is open**, so the clock does not cover the dialog.
- **Admin: on a phone the section chips sit in two even rows** instead of leaving Users alone on a second row.
- **History shows the score's face on mood entries; Home's recent programs sit side by side without wide gaps.**
- **Soundscape: the Saved mixes column is wider on desktop**, so its heading stays on one line in Turkish too.
- **Admin opens Meditations first**; Users moved to `/admin/users/`.
- **A missing or removed article shows "Article not found"** with a heading and a way back, like a missing program or meditation, instead of an error with a Retry button that cannot help.

## [1.1.5] — 2026-10-30

### Fixed

- **The change-password dialog no longer closes on Escape or an outside click while the request runs**, matching the other form dialogs.
- **Mobile bottom bar had extra space under it while the browser's top bar was shown** (Firefox on Android; the cause is suspected, not yet confirmed on a device). The bar now ignores `env(safe-area-inset-bottom)`, which that browser fills with its toolbar height although the page does not opt in to edge-to-edge drawing.

### Changed

- **Mobile player controls fit on two rows.** Row 1: back 10 s, play/pause, forward 10 s. Row 2: restart, speed, and an icon-only Soundscape button (its name still says when a soundscape is playing). On screens up to 700 px tall the cover is wider and shorter, so every control fits above the bottom bar (checked at 360x640 and 390x700).
- **Admin: Users is the last tab**, and **Create user** is a dialog opened from a button at the top of the user list. The one-time temporary password still shows above the list.
- **Settings: no always-open forms.** Changing the password is a dialog opened from a **Change password** button in the profile section. Importing data is a dialog opened from an **Import** button, and deleting the account is a dialog (email confirmation inside) opened from a **Delete account** button.
- **Program meditation cards open the meditation.** The whole row is the link, like the Home cards, not just the play button.
- **Today's suggestion shows its program** instead of the duration (a meditation without a program still shows the duration). `GET /api/meditation/daily-suggestion` now returns `program` (id, title, has_cover) when the meditation has one.
- **Mood history cards show the score's face**, the same one used when picking the score.
- **Filters are one row.** Library, Mood and Soundscape use a dropdown instead of wrapping chips; on Library the dropdown sits in the header next to the search box (one row on desktop, one stacked row on mobile). History puts its date range and "Notes only" behind one filter button.
- **Program page, desktop:** the session list is on the left; cover, description and progress are in a glass section on the right. On mobile the order is unchanged and the start button sits under the description.

## [1.1.4] — 2026-10-30

### Added

- **Searchable meditation picker.** "Add existing meditation" now opens a search box (by meditation or program name, ignoring case and accents) over a card list that shows each meditation's duration and every program it belongs to. Clicking a card adds it.

- **Add to another program.** The meditation menu in a program has a new "Add to another program" entry that opens a searchable program list. The "Add to a program" dialog for meditations without a program uses the same list.

### Changed

- `GET /api/meditation/library` now returns `programs` (every program a meditation belongs to) on each meditation.

## [1.1.3] — 2026-10-30

### Added

- **Rename a meditation** from the admin UI (`PUT /api/meditation/meditations/{id}/name`, admin only). The menu entry sits next to "Edit description", both for meditations in a program and for those without one.

- **Remove a program's cover** (`DELETE /api/meditation/programs/{id}/cover`, admin only, idempotent): the program edit dialog shows "Remove the cover" while a cover is set.

### Fixed

- **Sound upload dialog** no longer scrolls sideways: the hidden icon file input was dialog-wide because the styled input's width overrode `sr-only`.
- **Deleting a program** leaves its detail view only after the delete succeeded; a failed delete no longer navigates away.
- **A deep link to a program that no longer exists** falls back to the programs list instead of loading nothing.
- **Meditations without a program** can now be deleted and edited from the admin menu; 1.1.2 only offered play and "Add to a program" there.

## [1.1.2] — 2026-10-29

### Added

- **Delete programs and meditations from the admin UI** (`#106`): the overflow menu and detail view of a program get "Delete program", and each meditation in a program gets "Delete meditation". Both ask for confirmation first; deleting a program keeps its meditations in the library. The endpoints already existed.

### Fixed

- **Deep link to a program** (`/admin/meditations/<id>/`) no longer sticks on "Loading…": the meditations list loads on first open.

### Security

- **Dependency advisories** (`#102`): `rustls-webpki` 0.103.16 (RUSTSEC-2026-0382, distrusted intermediates could be accepted) and `webpki-roots` 1.0.11 (RUSTSEC-2026-0381, emSign intermediates); the lockfile of 1.1.1 still pinned the vulnerable versions.

## [1.1.1] — 2026-10-29

### Changed

- **Streamed audio uploads** (`#98`): meditation and soundscape audio is streamed to a scratch file under `$MEDIOSS_DATA_DIR/tmp` and validated, converted and probed from disk, so memory no longer grows with the file (release-mode peak RSS stays at about 40 MB for 20, 100 and 200 MB uploads; it was 77, 131 and 133 MB). Free space is checked up front and an upload is refused with `507` when it is below the configured limit; the `413` answer is unchanged. Keep free disk of at least twice the largest upload (staged input plus converted copy).

## [1.1.0] — 2026-10-29

### Added

- **Favorite meditations** (`#85`, `#86`, `#93`): a heart in the Player toggles a favorite; the Library's Favorites chip lists them newest-first as a full-width list naming every program the meditation belongs to. Favorites are per-user and purged with the user or meditation; data export/import does not carry them (known limit, documented in ARCHITECTURE.md).
- **Env-driven upload limits** (`#83`): `MEDIOSS_MAX_UPLOAD_BYTES`, `MEDIOSS_MAX_SOUND_UPLOAD_BYTES` and `MEDIOSS_MAX_COVER_BYTES` (defaults unchanged), validated at startup; README documents them (`#89`).
- **Favicon set** (`#81`): SVG/ICO favicons, Apple touch icon, web manifest and robots.txt.

### Fixed

- **Read-only container startup** (`#90`, `#91`): media scratch files now live in `$MEDIOSS_DATA_DIR/tmp` and `TMPDIR` points there, so the read-only-root Compose deployment can transcode and probe durations again (the published 1.0.0 image was broken for MP3/WAV/soundscape uploads); startup errors that occur before logging now print to stderr instead of exiting silently.
- **Early 413 for uploads** (`#84`): declared-oversize uploads are rejected before buffering, with multipart headroom for sound uploads.
- **Library search cards** (`#94`): search results keep their tile width instead of collapsing to ~50 px.
- **Sidebar and icon-rail scrolling** (`#92`, `#95`): in short windows the sidebar and the icon rail scroll on their own, rail tooltips live outside the scroll box (never clipped, no stray horizontal scrollbar) and survive a focus scroll.
- **Docker publish workflow** (`#78`, `#82`): publishes to ghcr.io with the built-in token; invalid env fixed, strict semver tag filter, `packages:write` scoped to the publish job.

### Performance

- **Duration probe** (`#88`): uploaded audio is staged straight to disk for the probe, removing two full in-memory copies (release-mode peak for a 100 MB upload: 243 MB → 156 MB).

### CI

- Lockfile and dependency guards (`#86`, `#87`): `cargo metadata --locked` check and an rsa-absent guard that fail on a stale lock.

## [1.0.0] — 2026-10-25

First tagged release. Everything below is relative to the pre-tag development history.

### Added

- **Custom date ranges** for History and Statistics: a shared popover with quick presets plus inclusive from/to local dates, validated on both the client and the backend (`from ≤ to`, at most 366 days).
- **Library state filters** — All / Completed / In progress / Not started — replacing category chips as the way to narrow the library.
- **Slider-style mood picker**: a never-wrapping five-stop track that fills to the chosen score, with a per-score expressive face (sad → nervous → meh → smiley → wink) in both picker sizes; keyboard and screen-reader behavior unchanged (native radios).
- **Program hero**: full-width cover with the scrim caption treatment shared by program cards, the player cover and the program page.
- **Active soundscape state**: the playing soundscape's button shows a filled, highlighted state.
- **About panel** in Settings over the new public `GET /api/meta`: app name, version (from the binary's Cargo version), source link, AGPL-3.0-or-later license, and the canonical donate link.
- **Per-module media roots** (`#30`): uploaded files now live under `media/meditation/`, `media/soundscape/`, and `media/identity/{user_id}/`; startup migrates a pre-0.5.0 flat `media/` layout once by renaming — no data loss, database keys unchanged.

### Changed

- **Soft-glass controls** (`#26`, `#28`): chips, text inputs, selects, textarea, toggle, checkbox, popover triggers and the mood stops use the glass-control treatment (translucent fill, rim, blur) with opaque fallbacks for reduced-transparency and no-backdrop-filter browsers; contrast tests composite the control fill over every surface at ≥ 4.5:1.
- **Demo covers** (`#24`): Unsplash photography for demo content with the unified overlay program card; cover scrim reaches full strength before the caption band so text holds 4.5:1 on any artwork.
- **CI hygiene** (`#29`): push builds run on `main` only, docs-only commits skip both workflows, pull-request Docker builds prove a single architecture, and concurrent runs on the same ref cancel their predecessor.

### Security

- `#23` split publishing out of every build: the Docker image publishes **only** on stable semver tags (`vX.Y.Z`, no prerelease), in one atomic push; `latest` always tracks the last stable release.
