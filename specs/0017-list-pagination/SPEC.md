---
title: List pagination
id: 0017-list-pagination
status: in_progress
capability: web-experience
created: 2026-12-24
supersedes:
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-25
---

# Spec 0017 — List pagination

## Intent

The owner reports that the meditation Library stutters a little when it opens, because it loads and lists all of its content at once. He asked that every list in MediOSS is divided into pages by the server and loads more as the user scrolls. After this change a screen first receives and shows only a bounded part of each list, and the rest arrives when the user gets near it. Searches, filters, favorites, playback order and saved mixes still work on the whole list, not only on the part that is on screen.

On his instance the Library shows the cards of all 173 programs when it opens. SC-001 measured it on a copy with his counts ([MEASUREMENT.md](MEASUREMENT.md)): the stutter he reports did not show on the measuring machine, so it is not proven that loading in batches fixes it. In a browser-only simulation that loaded 24 items, batching cut what the Articles overview downloads before any scroll from 14.1 MB to 3.4 MB. Card-sized cover images are a separate change that comes first.

## Terminology

- **List** — any collection of items that the server returns and that can grow without a fixed limit. [Lists in scope](#lists-in-scope) names them all.
- **Batch** — the part of a list that one server answer carries, in the order of the list.
- **Loaded part** — the batches of a list that the screen has received so far.
- **Card row** — one category's cards, or the favorite programs, in a row that scrolls sideways. Each card row loads as a list of its own.
- **Grouped view** — a view that shows a list under category headings.
- **Choice list** — a list of categories or tags that the user picks a filter or a form value from.
- **Picker** — a list inside an admin dialog from which the admin chooses one meditation or one program. It has a search.
- **Automatic loading** — a batch loads because the user scrolled near the end of the loaded part (FR-006) or because the visible area is not full (FR-007).
- **Load more control** — a visible button after the last loaded item that loads the next batch.
- **List pattern** — one of the four ways a list loads: down the page with automatic loading, down the page with _Load more_ only (FR-016), card row, and picker.
- **Owner data set** — a test instance with the counts of the owner's own instance: 173 programs in 16 categories, 1,067 meditations, 754 articles in 19 categories, 208 sounds in 12 categories and 2 saved mixes. A13 covers what these counts leave open.
- **Large data set** — a test instance that is larger than the owner data set in every count: 1,000 programs in 20 categories (one category holds 200), 3,000 meditations (300 of them in one program, 300 in no program), 1,500 articles in 20 categories (one holds 200), 400 sounds in 20 categories (one holds 60), and 120 each of favorite programs, favorite meditations, favorite articles, tags, saved mixes, notes on one meditation, mood entries and users.

## Lists in scope

Some lists feed more than one screen. A list becomes bounded only in the delivery step that converts every screen in its _Read by_ column. Until then it stays whole, and its screens work as today. The last column names the stories of that step.

| List | Read by | Today | Bounded with |
| --- | --- | --- | --- |
| Programs | Library; Admin (program list, program picker, program choice of the audio upload) | Whole | US1, US3, US11 |
| Meditation categories | Library, Program, Admin | Whole | US1, US3, US11 |
| Meditations | Library search and tag results; Admin (meditations in no program, meditation picker) | Whole | US3, US11 |
| Offered tags | Library | Whole | US3 |
| Favorite programs, favorite meditations | Library | Whole | US3 |
| Meditations of a program | Program; Home continue card; Admin (program detail, exclusions of the meditation picker) | Whole | US6 |
| Notes of a meditation | Player, completion dialog | Whole | US6 |
| Recent programs | Home, which shows at most five | Whole unless a limit is given | US6; server limit only, no change on screen |
| Articles | Articles (overview, category, search, favorites); Admin | Whole | US7 |
| Article categories | Articles, article page, today's article on Home, Admin | Whole | US7 |
| Sounds, sound categories | Soundscape, mixer dialog of the Player, Admin | Whole | US8 |
| Saved mixes | Soundscape, mixer dialog of the Player | Whole | US8 |
| Mood entries | Mood, recent mood on Home | In batches, button only | US9 |
| Timeline | History | In batches, button only | US9 |
| Users | Admin | Whole | US10 |
| All tags | Admin (tag list, tag choice of a meditation) | Whole | US10 |

## User Stories

### US1 — The Library opens with only what I can see (Priority: P1)

As a member, I want the Library to show its first programs without loading all of them, so that a large Library opens and scrolls without stutter.

Priority reason: this is the screen the owner feels today.

**Independent test:** on the large data set open the Library, count the program cards, then scroll down the page and sideways in one row, and confirm that more arrive until every program was shown once.

- **S1** **Given** the large data set, **when** a member opens the Library, **then** each category row shows its first programs and most programs are not loaded yet (FR-001, FR-019).
- **S2** **Given** a category row with more programs, **when** the member scrolls it sideways near its end, **then** the next programs are added after the last one and the visible cards do not move (FR-006, FR-020).
- **S3** **Given** more categories than were loaded, **when** the member scrolls down near the last row, **then** the next category rows appear in category order (FR-006, FR-033).
- **S4** **Given** a category of 200 programs, **when** the member chooses _Show all_ and scrolls to the end, **then** all 200 are listed once in the usual order and the end of the list is stated (FR-003, FR-010, FR-021).
- **S5** **Given** the next batch fails to load, **when** the failure is shown, **then** the programs already loaded stay usable, and _Try again_ loads the missing batch (FR-009).

### US2 — Every list answer has a bounded size (Priority: P1)

As the operator of a small server, I want the server never to send a whole growing list in one answer, so that the size of one answer does not grow with my content.

Priority reason: the owner asked for paging on both sides, and every screen depends on it. The P1 part covers only the lists that US1, US3 and US11 use; each other list follows with the story in its table row.

**Independent test:** on the large data set, request each bounded list directly without naming a size, then follow it to the end, and compare the collected items with the full content.

- **S1** **Given** a bounded list with more items than one batch, **when** it is requested without a size, **then** the answer holds one batch and says that more follow (FR-001).
- **S2** **Given** an unchanged list, **when** it is followed batch by batch to its end, **then** every item was returned exactly once in the order of the list (FR-003).
- **S3** **Given** a size of 0 or 101, or a damaged continuation, **when** the list is requested, **then** the request is refused as invalid (FR-002).
- **S4** **Given** the continuation from one member's favorites, **when** another member uses it, **then** no item of the first member is returned (FR-005).
- **S5** **Given** a member who has paged through half of a list, **when** another person adds and removes items and the member continues, **then** every item that kept its place is shown and none is shown twice (FR-004, FR-035).

### US3 — Search, filters and favorites still cover the whole Library (Priority: P1)

As a member, I want a search or a filter to look at everything, so that I never miss a meditation because it was not loaded yet.

Priority reason: filters that see only the loaded part would give wrong answers, so US1 cannot ship without this.

**Independent test:** on the large data set, search for, filter by and favorite an item that sits at the end of the list, without scrolling first, and confirm that each finds it.

- **S1** **Given** a meditation that is not in the first batch, **when** the member searches for its name, **then** it is found (FR-022).
- **S2** **Given** 120 meditations that match a search, **when** the results appear, **then** the announced number of results is 120 although fewer are loaded (FR-023).
- **S3** **Given** completed programs only in the last category, **when** the member chooses _Completed_, **then** exactly those programs appear in a sideways row under their heading (FR-019, FR-022).
- **S4** **Given** a batch is still loading, **when** the member changes the filter, **then** the list starts again for the new filter and the late batch never appears in it (FR-011).
- **S5** **Given** 120 tags in use, **when** the member opens the Library, **then** every one of them is offered (FR-018).

### US4 — Lists work with a keyboard and a screen reader (Priority: P1)

As a member who uses a keyboard or a screen reader, I want to load more on my own terms and to get past a list, so that lazy loading does not lock me in.

Priority reason: scroll loading is unusable for some members without this, and spec 0011 commits to WCAG 2.1 AA.

**Independent test:** with a keyboard only, load a second batch, then leave the list and reach what follows it without loading the rest. Repeat with a screen reader running.

- **S1** **Given** a list with more items, **when** a keyboard user moves on from the last loaded item, **then** they reach _Load more_, and after it what follows the list, without loading the rest (FR-013).
- **S2** **Given** focus on _Load more_, **when** the member activates it, **then** the control stays in place with focus while the batch loads, the new items appear before it, and their number is announced (FR-014, FR-015).
- **S3** **Given** focus on _Load more_, **when** the batch fails, **then** the control becomes _Try again_ and keeps focus (FR-009).
- **S4** **Given** focus on _Load more_, **when** the last batch has loaded, **then** focus moves to the text that states the end of the list (FR-010).
- **S5** **Given** a list with other content below it, **when** a member scrolls to its end, **then** nothing loads by itself and the content below can be reached (FR-016).

### US5 — Back keeps my Library filter (Priority: P2)

As a member, I want Back to return me to the filter I had chosen, so that I do not have to choose it again.

Priority reason: Articles does this already. Without it, a member who filtered a long Library starts again after every program.

**Independent test:** choose _Completed_ in the Library, open a program, press the browser's Back button, and confirm that _Completed_ is still chosen.

- **S1** **Given** a chosen progress state, category or _Favorites_ in the Library, **when** the member opens a program and presses Back, **then** the same choice is active and its list starts at the top (FR-017).
- **S2** **Given** the same choice, **when** the member reloads the page, **then** it is still active (FR-017).
- **S3** **Given** a member who opens the Library from the navigation, **when** it appears, **then** _All_ is chosen (PB-3).

### US6 — Long programs and notes load as I scroll (Priority: P2)

As a member, I want a long program and a long list of notes to load in parts while the program still knows what comes next, so that I can practice in order. As the admin, I want to reorder such a program safely.

Priority reason: these lists are shorter than the Library, but "Continue" and the program order must not break. The admin's program detail reads the same list, so it changes in the same step.

**Independent test:** complete the first 250 meditations of the 300-meditation program, open the program, and confirm that _Continue_ opens number 251 before anything is scrolled. Then, as the admin, move the last loaded meditation down one place, read the whole order, and confirm that only two meditations changed places.

- **S1** **Given** the next meditation is not in the loaded part, **when** the program opens, **then** the main action still reads _Continue_ and opens that meditation (FR-024).
- **S2** **Given** a program in progress, **when** Home opens, **then** the continue card names the next meditation, wherever it is in the program (FR-024).
- **S3** **Given** 120 notes, **when** the Player opens, **then** the newest notes appear first and older ones load further down (FR-006, FR-010).
- **S4** **Given** a program that is not fully loaded, **when** the admin moves a meditation, **then** it changes places with its neighbor and the order of all others stays (FR-028).
- **S5** **Given** another admin has moved or removed the neighbor meanwhile, **when** the admin moves the meditation, **then** the move is refused, the reason is shown and nothing changes (FR-028).
- **S6** **Given** another admin has added or removed a different meditation meanwhile, **when** the admin moves the meditation, **then** it moves one place (FR-028).

### US7 — Articles load as I scroll (Priority: P2)

As a member, I want the Articles list to behave like the Library, so that I learn one way to browse.

Priority reason: the owner's 754 articles are the largest number of cards that one screen shows today, but he reports the stutter in the Library.

**Independent test:** repeat the tests of US1 and US3 on Articles with the large data set, then open Admin → Articles and confirm that an article from the end of the list can be reached and edited.

- **S1** **Given** the Articles overview, **when** the member scrolls down or sideways, **then** category rows and articles load as in the Library, newest first inside a category (FR-019, FR-020, FR-033).
- **S2** **Given** a search or the favorites view, **when** it is chosen, **then** it covers all articles, and each category heading appears once with its articles below it, however many batches load (FR-022, FR-033).
- **S3** **Given** the admin's article list, **when** the admin loads further batches, **then** articles appear under their category in the same order (FR-033).

### US8 — Sounds and saved mixes stay complete (Priority: P2)

As a member, I want sounds and mixes to load in parts while my saved mixes keep all their sounds, so that nothing I saved seems lost.

Priority reason: a mix that loses sounds would look like data loss, and the owner's 208 sounds already need several batches, but he reports no problem on this screen.

**Independent test:** save a mix whose sounds are at the end of the sound list, reload Soundscape, load the mix without scrolling, and confirm that every sound and volume is there and no warning shows.

- **S1** **Given** a saved mix with sounds that are not in the loaded part, **when** the member loads it, **then** all its sounds appear with their volumes and no missing-sound warning shows (FR-025).
- **S2** **Given** a saved mix that is not in the loaded part, **when** it was the last used mix and a meditation starts, **then** the Player uses it as it does today (FR-026).
- **S3** **Given** the mixer dialog, **when** the member chooses _Random_, **then** any sound of the instance can be picked, not only loaded ones (FR-027).
- **S4** **Given** a phone, where the sounds stand below the saved mixes, **when** the member scrolls past the saved mixes, **then** no further mixes load by themselves and the sounds are reached (FR-016).
- **S5** **Given** the admin's sound categories, **when** the admin sees the count of a category, **then** it counts all of its sounds (FR-030).

### US9 — Mood and History load older entries the same way (Priority: P3)

As a member, I want Mood and History to follow the same rules as every other list, so that they behave alike.

Priority reason: both already load in parts through a button, so the gain is consistency.

**Independent test:** open History with 120 events, scroll to the end without pressing a button, and confirm that every event is listed once. Then open Mood on a phone and confirm that the insights below the entries can be reached.

- **S1** **Given** History with more events than one batch, **when** the member scrolls near the end, **then** older events are added without pressing a button (FR-006).
- **S2** **Given** Mood on a wide screen, where nothing stands below the entries, **when** the member scrolls near the end, **then** older entries are added without pressing a button (FR-006).
- **S3** **Given** Mood on a phone, where the insights stand below the entries, **when** the member scrolls past the entries, **then** older entries load only through _Load more_ (FR-016).
- **S4** **Given** a range change while older entries load, **when** the new range appears, **then** it holds only entries of that range (FR-011).
- **S5** **Given** a member who loaded three batches of mood entries, **when** they edit one, **then** all three batches stay loaded (FR-032).

### US10 — Admin-only lists load in parts (Priority: P3)

As the admin, I want the user list and the tag list to load in parts too, so that no list in the product is an exception.

Priority reason: one person uses these lists, and no member screen reads them.

**Independent test:** with 120 users, open the user list, reach the last user, disable that user, and confirm that the loaded part and the scroll position stay.

- **S1** **Given** 120 users, **when** the admin scrolls the user list, **then** further users load in email order (FR-006).
- **S2** **Given** a list scrolled past its first batch, **when** the admin changes or deletes an item, **then** the loaded part and the scroll position stay (FR-032).
- **S3** **Given** a new user whose email sorts outside the loaded part, **when** the user is created, **then** a visible message confirms it, and the user appears when that batch loads (FR-034).
- **S4** **Given** 120 tags, **when** the admin sets the tags of a meditation, **then** every tag can be chosen (FR-018).

### US11 — Admin meditation screens stay correct with the Library (Priority: P1)

As the admin, I want the program list, pickers and counts to stay complete when the Library's lists are split, so that I can still manage everything I own.

Priority reason: these screens read the same lists as the Library, so US1 and US3 cannot ship without this.

**Independent test:** on the large data set, open Admin → Meditations by the address of a program from the end of the list, then find a meditation from the end of the list in the picker and add it to that program.

- **S1** **Given** a category with 200 programs, **when** the admin sees its count, **then** it reads 200, whatever is loaded (FR-030).
- **S2** **Given** an admin address of a program that is not in the first batch, **when** it is opened, **then** that program opens (FR-031).
- **S3** **Given** the dialog to add a meditation to a program, **when** the admin searches for a meditation that is not loaded, **then** it is found, and meditations already in the program are not offered (FR-029).
- **S4** **Given** 1,000 programs, **when** the admin uploads audio, **then** any program can be found and chosen (FR-029).
- **S5** **Given** 300 meditations in no program, **when** the admin loads further batches, **then** all 300 can be reached (FR-001, FR-012).
- **S6** **Given** a program list scrolled past its first batch, **when** the admin edits a program, **then** the loaded part and the scroll position stay (FR-032).

## Functional Requirements

### Lists on the server

- **FR-001** (US1, US2, US11) WHEN a list in scope is requested THE SYSTEM SHALL return at most one batch, state whether more items follow, and give what is needed to ask for the next batch. A batch holds at most 50 items unless the request names another size.
- **FR-002** (US2) IF a request names a size below 1 or above 100, or carries a continuation that cannot be read, THEN THE SYSTEM SHALL refuse it as an invalid request and return no items.
- **FR-003** (US1, US2) WHILE a list does not change THE SYSTEM SHALL return every item exactly once, in the order of the list, over the batches from first to last, also when items share a name or a time.
- **FR-004** (US2) IF items are added, removed or moved while a list is followed THEN THE SYSTEM SHALL still return every item that kept its order relative to the other items.
- **FR-005** (US2) WHEN a list is continued THE SYSTEM SHALL apply the same sign-in, role and ownership rules and the same filters as for its first batch, and return and count only items that this caller may see.
- **FR-033** (US1, US7, US8, US11) WHEN a list feeds a grouped view THE SYSTEM SHALL order it by category order, then items without a category, and inside each category by the order of PB-1, so that further batches only add to the last group shown or start a later one.

### Loading in the web interface

- **FR-006** (US1, US6, US9, US10) WHEN the user scrolls to within one visible length of the end of the loaded part (one height of the scrolling area, or one row width in a card row) and more items follow, THE SYSTEM SHALL load the next batch and add it after the last item without moving the items in view.
- **FR-007** (US1) WHEN the loaded part does not fill the visible area and more items follow THE SYSTEM SHALL load further batches until the area is filled or the list ends.
- **FR-008** (US1) WHILE a batch is loading THE SYSTEM SHALL show a loading state after the last item, and SHALL NOT request the same batch a second time.
- **FR-009** (US1, US4) IF a further batch cannot be loaded THEN THE SYSTEM SHALL keep the loaded part usable, show the error after the last item, turn _Load more_ into _Try again_ without moving focus, and make no further attempt for that list until the user activates it.
- **FR-010** (US1, US4, US6) WHEN the last batch of a list that needed more than one batch has loaded THE SYSTEM SHALL remove _Load more_ and, in a list that runs down the page, state in text that the end is reached. If _Load more_ had focus, focus moves to that text, or to the last card of a card row.
- **FR-011** (US3, US9) WHEN the user changes a search, filter, category or range THE SYSTEM SHALL start the list again from its first batch, and discard any answer that belongs to the earlier choice.
- **FR-012** (US4, US11) WHILE more items follow THE SYSTEM SHALL offer _Load more_ after the last item, with an accessible name that includes the name of its list, so that every list can be completed without scrolling.
- **FR-013** (US4) WHILE more items follow THE SYSTEM SHALL let a keyboard user get from the last loaded item to _Load more_, and from there past the list, without loading the rest of the list.
- **FR-014** (US4) WHEN the user activates _Load more_ THE SYSTEM SHALL keep the control in place and focused while the batch loads, and add the new items before it. Automatic loading SHALL NOT move focus.
- **FR-015** (US4) WHEN a further batch has loaded or failed THE SYSTEM SHALL announce it once to assistive technology without interrupting: the number of new items, and the end of the list if it is reached, or the failure.
- **FR-016** (US4, US8, US9) WHERE other content or another list stands below a list in the same scrolling area of the current layout THE SYSTEM SHALL load further batches of that list only through _Load more_, never automatically. Card rows and choice lists are exempt.
- **FR-017** (US5) WHEN the user chooses a progress state, a category or _Favorites_ in the Library THE SYSTEM SHALL keep the choice in the page address, so that a reload and the browser's Back and Forward restore it, as Articles does today.
- **FR-018** (US3, US7, US8, US10, US11) WHEN a choice list is shown THE SYSTEM SHALL offer every choice without a scroll or _Load more_, and SHALL judge a category or tag in the page address against all choices. IF part of a choice list fails to load THEN THE SYSTEM SHALL show the error of that list and SHALL NOT drop a category or tag in the page address as unknown.
- **FR-032** (US6, US8, US9, US10, US11) WHEN the user adds, edits, deletes or reorders an item in a list THE SYSTEM SHALL show the result without shrinking the loaded part, returning to the top or losing the keyboard position.
- **FR-034** (US6, US8, US10, US11) WHEN an added or edited item belongs outside the loaded part THE SYSTEM SHALL confirm the action with a message that is visible and announced, and show the item when its batch loads. A newly saved mix shows at once, as today.
- **FR-035** (US2) WHEN a batch holds an item that is already in the loaded part THE SYSTEM SHALL show that item only once.

### Library and Articles

- **FR-019** (US1, US3, US7) WHEN the overview, or a progress state in the Library, is shown THE SYSTEM SHALL show category rows that scroll sideways under their usual headings, first load only a part of the rows and of each row's cards, and load further rows as the user scrolls down.
- **FR-020** (US1, US7) WHEN the user scrolls a card row sideways THE SYSTEM SHALL load more cards of that row only, and keep the _Show all_ control where it is offered today.
- **FR-021** (US1, US7) WHEN the user chooses one category THE SYSTEM SHALL list all of its items down the page, loaded as the user scrolls.
- **FR-022** (US3, US7) WHEN a search, tag, progress state, category or the favorites view is chosen THE SYSTEM SHALL apply it to the whole list, and show a category heading only if that category has a matching item.
- **FR-023** (US3) WHEN Library search results appear THE SYSTEM SHALL announce the number of all matches, not the number of loaded ones.

### Program and playback

- **FR-024** (US6) WHEN a program or its continue card is shown THE SYSTEM SHALL decide its main action, its progress and the name of the next meditation from all meditations of the program, loaded or not.
- **FR-028** (US6) WHEN the admin moves a meditation up or down in a program THE SYSTEM SHALL exchange it with the direct neighbor the admin saw, or the next one if that neighbor is not loaded yet, and keep the order of all others. IF the meditation is no longer in the program, or that neighbor is no longer its neighbor, THEN THE SYSTEM SHALL refuse the move and change nothing. Any other change to the program since it was loaded SHALL NOT block the move.

### Soundscape and mixer

- **FR-025** (US8) WHEN a saved mix is loaded THE SYSTEM SHALL restore all of its sounds and volumes whether or not they are in the loaded part, and warn about missing sounds only if a sound no longer exists.
- **FR-026** (US8) WHEN a meditation starts with an empty mix THE SYSTEM SHALL find the last used saved mix among all saved mixes of the user.
- **FR-027** (US8) WHEN a random mix is made THE SYSTEM SHALL choose from all sounds of the instance.

### Admin

- **FR-029** (US11) WHEN the admin chooses a meditation or a program in a picker, or the program of an audio upload, THE SYSTEM SHALL search all of them, apply the present exclusions, and load the matches in batches.
- **FR-030** (US7, US8, US10, US11) WHEN an admin list shows a count THE SYSTEM SHALL count the whole list.
- **FR-031** (US11) WHEN an admin opens an address or action that names one item THE SYSTEM SHALL open that item whether or not it is in the loaded part.

### PRESERVED

Observed in the current product on 2026-12-24.

- **PB-1** The order of lists stays: programs, meditations, categories, tags, favorites and mixes by name, with unreadable mix names last; articles newest first; sounds by name inside their category; program meditations in program order; notes, mood entries and timeline newest first; recent programs by last use; users by email.
- **PB-2** Library and Articles show groups in category order, leave out categories without a match, and put programs without a category last. An article search and the article favorites view are grouped on screen in the same way, newest first inside a category. _Show all_ on an overview row moves focus to that category's heading.
- **PB-3** Opening the Library from the navigation starts on _All_. The Library search and tags, and the article search, category and favorites view, stay in the page address and survive a reload. Every page opens at the top.
- **PB-4** The Library search matches the name, program or category of a meditation without regard to case or accents, combines with several tags (all must match), and shows the empty state that names the active filters.
- **PB-5** The main program action reads _Start_, _Continue_ or _Play again_ by the rules of spec 0009 FR-039, and is unavailable for a program without meditations.
- **PB-6** Loading a saved mix stops playback, never starts it, and restores saved volumes. A newly saved mix is visible at once.
- **PB-7** A reorder that fails returns to the earlier order and shows the reason. The first meditation cannot move up, and the last of the whole program cannot move down.
- **PB-8** Mood and History keep their ranges, the notes-only filter and loading without duplicates or omissions (spec 0009, PB-9 and PB-10). Mood insights and statistics count the whole range.
- **PB-9** A data export holds all of the user's own records. Export, import, account deletion and the daily picks do not depend on what a list has loaded.
- **PB-10** A regular member is refused on the user list and the list of all tags, and nobody sees another user's favorites, notes, mixes, mood entries or timeline.
- **PB-11** After sign-out, no list of the former user can be shown again with Back (spec 0013, FR-014).
- **PB-12** The category dropdowns keep their three rules, judged on the whole list: the Library offers only categories with programs, and _Uncategorized_ when a program has no category; Soundscape offers only categories with sounds; Articles offers every category.

## User Experience

Each list follows the same pattern in the Soft Glass design system (`docs/DESIGN_SYSTEM.md`), with no new visual language. No fixed design exists for this change. Copy is written for English and Turkish.

| State | What the user sees | Covered by |
| --- | --- | --- |
| First load, first load failed, empty, no match | The present states and their actions | PB-4; unchanged |
| Ready, more follow | Loaded items, then _Load more_ ("Daha fazla yükle"). Where automatic loading applies it is seldom reached by scrolling, because loading starts earlier | FR-006, FR-012 |
| Loading more | Loaded items stay; a loading state follows the last item and respects reduced motion | FR-008, FR-014 |
| Loading more failed | Loaded items stay; an error with _Try again_ follows the last item | FR-009 |
| End of list | A short text, only after more than one batch. History keeps its end text as it is today. A card row ends with its last card | FR-010 |
| Saved outside the loaded part | A visible message that names what was saved. Today most of these messages reach only screen readers | FR-034 |
| Session ended | The present sign-in redirect | FR-005 |

Accessibility: WCAG 2.1 AA as in spec 0011. _Load more_ and _Try again_ are at least 44 by 44 px and have a visible focus indicator. Announcements are polite. At 320 px width and at 400 % zoom, a list adds no sideways page scrolling. A card row stays usable by keyboard, and a focused card is fully in view as today.

## Key Entities

- **Batch** — an ordered set of items of one list, whether more follow, and the continuation for the next batch. It belongs to one list with one set of filters.

No stored user data is added or changed.

## Success Criteria

Times are the median of five runs on the reference machine of spec 0013, unless a criterion says otherwise.

- **SC-001** Before the first list changes, opening the Library is measured on the owner data set and recorded in three parts: waiting for the server, showing the list, and loading the images. The Articles overview is measured in the same way for comparison, because it shows more than four times as many cards. The owner sees these numbers before the work goes on. The same measures after the change are recorded beside them. The before-measurement is done (2026-12-25, [MEASUREMENT.md](MEASUREMENT.md)); the after-measurement is still open. SC-001 uses its own setup (the machine, data and number of runs recorded in MEASUREMENT.md), not the reference machine and five runs of spec 0013, and the after-measurement repeats that setup.
- **SC-002** On the large data set, the Library shows its first programs, and the Articles overview its first articles, within 1.5 seconds (the limit of spec 0013, SC-3).
- **SC-003** At 1440 by 900 px, opening the Library or the Articles overview loads at most 80 cards before any scroll, whatever the number of programs or articles. That is less than half of the owner's 173 programs.
- **SC-004** On the owner data set and on the large data set, while the Library or the Articles overview opens and while a person scrolls it from start to end, no tap, click or key press waits longer than 200 ms for a visible reaction. The longest wait of each run counts.
- **SC-005** For 100 % of the lists in scope, a request without a size returns at most 50 items, and following the list to its end returns every item exactly once.
- **SC-006** With 20 items added and 20 removed by a second person during paging, the screen shows no item twice, and none of the items that stayed is missing.
- **SC-007** Automated tests show, for each search, tag, progress state, category, favorites view and picker, that an item from the last batch is found without prior scrolling, and that the number announced for Library search results (FR-023) is exact.
- **SC-008** Automated tests in English and Turkish cover the loading, failed and end states on every screen in scope, and the accessibility scan reports no critical or serious violation in them. One keyboard-only run by a person for each of the four list patterns completes a list of three batches and leaves a list after its first batch.
- **SC-009** Automated tests show for every choice of the Library dropdown that Back from a program and a reload both restore it.
- **SC-010** After 20 moves in a program that is not fully loaded, including the first and the last loaded meditation, the complete order equals the expected order. Each of the two refusal cases of FR-028 leaves it unchanged.
- **SC-011** Every saved mix of the large data set loads with all its existing sounds, with 0 false missing-sound warnings.
- **SC-013** On the large data set, each further batch appears within 1 second of the scroll or activation that asked for it, also for a Library search, a tag filter, a progress state and an article search.

## Edge Cases

- **List shorter than one batch:** all items show, with no _Load more_ and no end text (History keeps its text).
- **Item count exactly one batch:** the list ends there; no empty further batch is offered.
- **Very tall or wide screen:** batches load until the visible area is filled (FR-007).
- **Layout changes while a list is open** (a turned phone, a resized window): FR-016 applies to the new layout, and the loaded part stays.
- **Item removed while paging,** including the last loaded one: the next batch continues from the same place. Opening the removed item shows the present not-found state.
- **Item added by someone else before the loaded part:** it appears after a reload or a new visit, not in the middle of reading.
- **Item renamed or moved by someone else while paging:** it can appear at its old or new place, or be absent until the next visit, but never twice.
- **Last loaded item deleted by the user:** if more items follow, they load; if nothing remains, the present empty state appears.
- **Filter changed several times quickly:** only the last choice is shown.
- **Fast scroll to the end:** batches load one after another in order, with no gaps.
- **Connection lost during scrolling:** one error with _Try again_ shows; scrolling does not repeat the request.
- **One category row fails to load more:** only that row shows the error; other rows keep working.
- **A category in the Library address that no longer exists or has no programs:** _All_ is chosen.
- **Session ends during scrolling:** the present sign-in redirect applies, and the user returns to the same address.
- **Role removed during scrolling:** the next batch of an admin-only list is refused.
- **Damaged or foreign continuation:** refused, or limited to the caller's own items; never a server failure (FR-002, FR-005).
- **Reorder while another admin changes the program:** FR-028 decides; the move is refused only if the meditation is gone or its neighbor changed.
- **Saved mix with a sound that was deleted:** the present warning shows, and the other sounds load.

## Assumptions

- **A1** "All lists" means every list in the table above. Fixed small groups are not lists: the latest mood entries on Home, the tags shown on one meditation, and the media of one article. The statistics calendar and the mood trend also stay whole: they are one value per day for a chart of the chosen range, not items that a user scrolls.
- **A2** Batch sizes are 50 by default and 100 at most, as Mood and History have today. For the plan: 6 category rows and 12 cards per row are a starting value for the overview; SC-003 sets the limit that counts.
- **A3** Mood and History gain automatic loading where nothing stands below the list, and keep their button, because the owner said all lists.
- **A4** Choice lists show all choices at once. The server still sends them in batches, and the interface collects them. A filter that hides choices would mislead.
- **A5** A list with content below it loads through _Load more_ only, because otherwise that content, for example the sounds below the saved mixes on a phone, would keep moving away.
- **A6** Back restores the Library filter but not the place in the list. Every page opens at the top today, also with Back, and that stays.
- **A7** This is a breaking change for anyone who reads a list from the server directly: a request that returned a whole list now returns its first batch, without a transition period. The owner confirmed that nothing but the web interface reads these lists. The changelog and the architecture document describe such answers today, so the release notes mark the change as breaking and both documents are updated. The project's own test data scripts, browser tests and speed measures read whole lists too, and change in the same step as each list.
- **A8** The benefit promised on the server side is a bounded answer size. How much the server reads to build an answer is not promised; SC-013 limits what the user waits.
- **A9** The browser's own page search and printing cover only the loaded part. The Library and Articles have their own search; the admin user list has none and stays in email order.
- **A10** Items scrolled out of view stay on the page. Removing them again is a decision for the plan if SC-004 needs it, and it must not break US4.
- **A11** The program choice of the audio upload, a plain dropdown today, becomes a searchable picker, because the owner's 173 programs already exceed the largest batch, and a plain dropdown would have to load them all.
- **A12** No total number of items is shown beside a list, except where a count is shown or announced today. Automatic loading is not a setting that users can switch off.
- **A13** The owner's counts do not say how items are spread, or how many tags, favorites, notes and users he has. The owner data set spreads items evenly over categories and programs (about 11 programs and 40 articles in a category, 6 meditations in a program), gives every program and article a cover, and has 20 tags. The recorded measurement states these values, and his own numbers replace them if he gives them.

## Out of Scope

- Restoring the place in a list with Back (the loaded part, the scroll position and the opened item). Deferred; it can become its own change.
- Keeping the ranges of Mood and History, the Soundscape category or the admin filters in the page address.
- Numbered pages, "jump to page" and a "back to top" button.
- New sorting and new filters, and a new search for users, notes, mixes or sounds.
- Smaller cover images and changes to media delivery (a separate change that comes first), and offline use.
- A change to the grouping or look of cards.
- Live updates of a list when another user changes it.
- Drag-and-drop reordering, or moving a meditation by more than one place.
- Data export and import, which are not list views (PB-9).
- Any promise about the cause of the present stutter. SC-001 did not reproduce it; a fix for its cause is a separate change, and this one goes on whatever the cause is, because the owner ordered it for every list.
- Split: proposed a separate spec for each area (Library with the shared behavior and its admin screens, Program and notes, Articles, Soundscape, Mood and History, admin-only lists); kept as one — the owner asked for all lists under one behavior. The areas ship one after another, in the steps of the _Bounded with_ column.

## Clarifications

### Session 2026-12-25

- Q: How many programs, categories, meditations, articles, sounds and saved mixes does the owner's instance hold? → A: "Sunucuda 173 program, 16 meditasyon, 19 makale ve 12 ses kategorisi, 1067 meditasyon, 754 makale, 208 ses ve 2 kayıtlı karışım var." (173 programs, 16 meditation categories, 19 article categories, 12 sound categories, 1,067 meditations, 754 articles, 208 sounds, 2 saved mixes)
- Q: What should the browser's Back button restore in the Library? → A: Only the filter, not the place in the list (FR-017, A6).
- Q: Does anything besides the web interface read the lists from the server? → A: No. Change them directly, and mark the change as breaking in the release notes (A7).

## Deviations

_None yet._
