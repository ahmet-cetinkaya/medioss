---
title: Library filters
id: 0014-library-filters
status: shipped
capability: meditation
created: 2026-12-04
plan: .agents/work/library-filters/plan.md
supersedes:
---

# Spec 0014 — Library filters

## Intent

A member who knows how much time they have, or what kind of practice they want, cannot narrow the Library to that today. The Library offers a text search (spec 0002, FR-047) and state filters (Completed, In progress, Not started, Favorites; see spec 0016), but nothing by length and nothing by theme beyond the program and category the admin chose. This change lets a member filter by length (under 10, 10 to 20, over 20 minutes) and by tags the admin defines, so a fitting meditation is one tap away. It extends the meditation capability (spec 0002) and changes what the Library shows only when a filter is chosen.

## Terminology

- **Duration band** — one of _Under 10 min_ (shorter than 10 minutes), _10 to 20 min_ (10 minutes up to and including 20), _Over 20 min_ (longer than 20). Duration is the stored decoded length of the meditation (spec 0002, FR-041).
- **Tag** — a short label the admin defines (for example "Sleep", "Beginner"). A meditation has zero or more tags. A tag has a name that is unique among tags under the same-name rule below.
- **Tag name** — the name as the admin typed it, with leading and trailing whitespace removed and inner runs of whitespace collapsed to one space. It is 1 to 40 characters and holds no control characters.
- **Same-name rule** — two tag names are the same when they are equal after folding case and diacritics the way the Library search does (spec 0002, FR-047), including the Turkish rules ("I", "İ", "ı" and "i"). Uniqueness, rename conflicts and the edge cases below all use this one rule.
- **Filter** — a choice that narrows the Library list. Filters combine with the existing search and state filters.

## User Stories

### US1 — Find a meditation that fits my time (Priority: P1)

As a member, I want to show only meditations of a length I choose, so that I can pick one that fits the time I have.

Priority reason: length is the first thing a member decides, and it needs no admin work to be useful.

**Independent test:** with meditations of 5, 10, 15, 20 and 25 minutes, choose each band and confirm exactly the meditations in that band are listed.

- **Given** meditations of 5, 10, 15, 20 and 25 minutes, **when** the member chooses _Under 10 min_, **then** only the 5-minute meditation is listed (FR-001).
- **Given** the same list, **when** the member chooses _10 to 20 min_, **then** the 10, 15 and 20-minute meditations are listed (FR-001).
- **Given** a duration band and a text search, **when** both are set, **then** the list shows meditations that satisfy both (FR-004).

### US2 — Find a meditation by theme (Priority: P1)

As a member, I want to filter by a tag such as "Sleep", so that I see the practice for the moment I am in.

Priority reason: the program and category the admin chose do not always match how a member thinks about a practice.

**Independent test:** tag two meditations "Sleep", filter by "Sleep", and confirm exactly those two are listed.

- **Given** meditations tagged "Sleep", **when** the member chooses the tag "Sleep", **then** only meditations with that tag are listed (FR-002).
- **Given** two tags chosen, **when** the list is shown, **then** only meditations that have both tags are listed (FR-003).

### US3 — The admin curates tags (Priority: P2)

As the admin, I want to create, rename and delete tags and put them on meditations, so that members get useful themes.

Priority reason: without tags the theme filter is empty, but the duration filter already works alone.

**Independent test:** as the admin create "Sleep", add it to a meditation, rename it to "Evening", delete it, and confirm the meditation keeps playing and loses the tag.

- **Given** the admin, **when** they create a tag with a valid tag name that is not the same as another tag's under the same-name rule, **then** it is stored (FR-006).
- **Given** a tag on meditations, **when** the admin deletes the tag, **then** the meditations stay and lose that tag (FR-008).
- **Given** a regular member, **when** they call any tag-management route, **then** the response is 403 (FR-009).

## Functional Requirements

- **FR-001** WHEN a member chooses a duration band THE SYSTEM SHALL list only meditations whose duration falls in that band (a meditation whose duration is unknown, stored as 0, is in no band).
- **FR-002** WHEN a member chooses a tag THE SYSTEM SHALL list only meditations that carry that tag.
- **FR-003** WHEN a member chooses several tags THE SYSTEM SHALL list only meditations that carry all of them.
- **FR-004** WHEN a duration band, tags, a text search or a state filter are combined THE SYSTEM SHALL list only meditations that satisfy all of them.
- **FR-005** WHEN a filter matches no meditation THE SYSTEM SHALL show an empty state that names the active filters and offers to clear them, never an error.
- **FR-006** WHEN the admin creates a tag with a valid tag name (1 to 40 characters, no control characters, whitespace trimmed and collapsed) that is not the same as another tag's under the same-name rule THE SYSTEM SHALL store it, and otherwise refuse it with a message that names the reason.
- **FR-007** WHEN the admin renames a tag THE SYSTEM SHALL keep it on every meditation that carries it and apply the same name and same-name rules.
- **FR-008** WHEN the admin deletes a tag THE SYSTEM SHALL leave the meditations intact and remove the tag from them.
- **FR-009** WHEN a regular member calls a tag-management or tag-assignment route THE SYSTEM SHALL respond with 403.
- **FR-010** WHEN the admin sets the tags of a meditation THE SYSTEM SHALL store exactly the chosen tags, at most 10 per meditation.
- **FR-011** WHEN the Library is shown with no filter chosen THE SYSTEM SHALL list what it lists today.
- **FR-012** WHEN a filter control is shown THE SYSTEM SHALL be operable by keyboard, state its current choice in text, and work in English and Turkish.
- **FR-013** WHEN the admin deletes a meditation, or the admin deletes a tag, THE SYSTEM SHALL leave no tag assignment that points at a missing meditation or a missing tag. Deleting a member's account touches no tag, because tags link only to meditations and are not per user.
- **FR-014** WHEN a request to any tag route comes from someone who is not signed in THE SYSTEM SHALL respond with 401.
- **FR-015** WHEN the Library offers tags to a member THE SYSTEM SHALL offer only tags carried by at least one meditation that member can list.
- **FR-016** WHEN a member chooses a duration band, tags or both THE SYSTEM SHALL put the choice in the page address, restore it when the address is loaded or reloaded, and ignore a tag in the address that does not exist or is not offered to that member.
- **FR-017** WHEN a member exports their data (spec 0008) THE SYSTEM SHALL leave tags out of the export, because tags belong to the instance and not to the member.

PRESERVED: the existing text search (FR-047), the state filters, the program and category grouping (FR-033) and meditation upload and deletion (spec 0002) keep working as they do today.

## User Experience

The Library header gains a length control (_All lengths_ and the three bands) and a tag control (a list of the tags in use, several can be chosen). Both sit beside the existing filters, show their current choice as text, and reset with one _Clear filters_ action. The admin manages tags under Admin → Meditations: a tag list with create, rename and delete, and a tag picker on each meditation. Copy is written for English and Turkish.

## Key Entities

- **Tag** — id, name (unique ignoring case).
- **Meditation tag** — links one meditation to one tag; removed with either.

## Success Criteria

- **SC-1** With meditations of 5, 10, 15, 20, 25 and unknown duration, each band lists exactly the meditations in it, and the unknown one in none (route test and one browser check).
- **SC-2** Tag filters list exactly the meditations with every chosen tag, and combine with a duration band and a search (route test with at least 30 meditations).
- **SC-3** Tag management returns 403 for a member and succeeds for the admin; deleting a tag or a meditation leaves no orphan assignment (route tests).
- **SC-4** The Library with no filter returns the same list as before the change (existing library tests still pass unchanged).
- **SC-5** The filter controls pass the accessibility scan in English and Turkish and are reached by keyboard (the existing a11y project).
- **SC-6** Create "Sleep", then try "sleep", " SLEEP " and, for Turkish, "ISIK" against "ışık": each is refused as the same tag, and a name of 41 characters or with a control character is refused (route tests, one rule).
- **SC-7** A tag route returns 401 when signed out, a member's tag list holds only tags in use on meditations they can list, and the export holds no tag (route tests).
- **SC-8** Choose a band and a tag, reload the page, and the same filters are active; an unknown tag in the address is ignored (one browser check).
- **SC-9** Filtering the reference data set (spec 0013) stays within the library list server time target of that spec.

## Edge Cases

- A meditation of exactly 10 or 20 minutes is in _10 to 20 min_; one second under 10 minutes is in _Under 10 min_.
- Tag names the same-name rule treats as equal ("Sleep", "sleep", "Sleép") are one tag.
- Renaming a tag to the name of another tag is refused with a clear message.
- A tag with no meditation is still listed to the admin but not offered to members.
- Many tags: the member's tag control stays usable by keyboard and does not scroll the page sideways at 320 px.

## Assumptions

- Tags attach to meditations, not programs, because length and theme are per meditation. Program grouping stays as it is.
- Filters are not remembered between visits. A remembered filter can hide meditations and confuse a returning member.
- Tag names are not translated; the admin writes them in the language they choose.
- The duration bands are fixed, because three cover the stated need and a configurable range would need settings.
- A filter chosen in the Library is reflected in the page address (FR-016) so it can be reloaded.

## Out of Scope

- Tags on programs or articles, tag colours, tag suggestions and automatic tags.
- Sorting the Library, or a free-form minute range.
- Per-user tags, and quotas or admin insight (parked).
- Remembering filters between visits.

## Clarifications

- Q: Are tags in the data export (spec 0008)? A: No, tags belong to the instance and not to the member (FR-017). Answered 2026-12-04.

## Deviations

- **Tag same-name fold.** The tag name rule also maps the Turkish dotless `ı` and dotted `İ` to `i` before it folds case and accents, so "ISIK" and "ışık" are one tag (SC-6). The Library search fold does not do this, so the two folds differ on purpose.
- **Invisible characters and punctuation.** A tag name also refuses invisible format characters (soft hyphen, zero-width and direction marks), so two tags cannot look the same. The tag fold keeps punctuation, unlike the Library search fold.
- **Address and API shape.** The `tag` query parameter takes comma-separated tag ids, and the page address repeats `tag`. Tags offered to members come from `GET /meditation/library/tags`, not from the library list.
- **Length filter removed.** The owner removed the duration band filter after this spec shipped. The Library has the tag filter only. FR-001, the duration parts of FR-004 and FR-016, US1, SC-1 and the duration part of SC-2 and SC-9 no longer apply. The API has no `duration` parameter and the page address has no `len` parameter.
