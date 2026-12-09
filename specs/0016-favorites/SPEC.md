---
id: 0016-favorites
title: Favorites: programs, meditations and articles
status: shipped
capability: meditation
created: 2026-12-07
---

# Intent

Enable users to favorite programs and articles alongside meditations. Favorite programs and meditations are listed in name order; favorite articles follow the Articles list order (newest first, spec 0010 FR-010). Favorites are private to each user.

# Terminology

- **Favorite Program**: A program explicitly marked as a favorite by a specific user.
- **Library Favorites View**: The Library screen view under the "Favorites" filter showing favorite programs on top and favorite meditations below, each with its own empty state.
- **Favorite Article**: An article explicitly marked as a favorite by a specific user.
- **Articles Favorites View**: The Articles list under the "Favorites" choice of the article category dropdown (next to "All"), showing only the caller's favorite articles.

# User Stories

## US1: Favorite a Program

As a signed-in user, I want to favorite a program from its detail page so I can easily find it later.

- **Given** I am on a program's detail page,
- **When** I click the heart button to favorite the program,
- **Then** the program is saved as a favorite for my account, and the heart icon reflects its favorited state.

## US2: Combined Library Favorites View

As a signed-in user, I want to view my favorite programs and favorite meditations together under the Library Favorites filter.

- **Given** I have favorite programs and favorite meditations,
- **When** I select the "Favorites" filter in the Library,
- **Then** I see "Favorite programs" on top and "Favorite meditations" below, both sorted in name order, each with its own section header and empty state when empty.

## US3: Per-User and Private Favorites

As a user, I want my favorites to be private to my account.

- **Given** User A favorites a program,
- **When** User B views their library or programs,
- **Then** User A's favorite does not appear for User B.

## US4: Favorite an Article

As a signed-in user, I want to favorite an article from its page so I can find it again.

- **Given** I am reading an article,
- **When** I click the heart button,
- **Then** the article is saved as a favorite for my account, and the heart shows its favorited state; clicking again removes it.

## US5: Articles Favorites View

As a signed-in user, I want to show only my favorite articles in the Articles list.

- **Given** I have favorite articles,
- **When** I choose "Favorites" in the article category dropdown (the choice after "All"),
- **Then** only my favorite articles are listed, in the usual Articles order, grouped by category, and a search narrows them further. "Favorites" and a single category are separate choices of the same dropdown.
- **Given** I have no favorite article,
- **When** I choose "Favorites",
- **Then** I see "No favorite articles yet" with a hint to tap the heart on an article.
- **Given** I chose "Favorites",
- **When** I reload the page or use the browser back button,
- **Then** the same view is shown (the choice is kept in the address as `?favorites=1`).

# Functional Requirements

- **FR-001**: The system must persist per-user program favorites in the `meditation_program_favorites` table (`user_id`, `program_id`, `created_at`).
- **FR-002**: Endpoints `PUT /api/meditation/programs/{id}/favorite` and `DELETE /api/meditation/programs/{id}/favorite` must manage program favorites idempotently and return `404 Not Found` for unknown program IDs.
- **FR-003**: `GET /api/meditation/programs/favorites` must return the caller's favorite programs in name order.
- **FR-004**: Favorite meditation lists must follow name order.
- **FR-005**: Deleting a program must purge all associated program favorites. Deleting a user must purge all of their program favorites.
- **FR-006**: The system must persist per-user article favorites in the `articles_favorites` table (`user_id`, `article_id`, `created_at`).
- **FR-007**: Endpoints `PUT /api/articles/articles/{id}/favorite` and `DELETE /api/articles/articles/{id}/favorite` must manage article favorites idempotently, for any signed-in user, and return `404 Not Found` for unknown article IDs.
- **FR-008**: Every article returned to the caller (list, detail) must carry a boolean `favorite` that is true only when the caller favorited it.
- **FR-009**: `GET /api/articles/articles?favorite=true` must return only the caller's favorite articles, in the same order as the unfiltered list, and must compose with the category and search filters.
- **FR-010**: The Articles list must offer "Favorites" as a choice of the article category dropdown, right after "All", keep the choice in the address as `?favorites=1`, and show its own empty message when the caller has no favorite article.
- **FR-011**: Deleting an article must purge its favorites. Deleting a user must purge all of their article favorites.
- **FR-012**: Every card or row that shows a favorited program, meditation or article in the Library, the Program page and the Articles list must show a heart at its top right, named "Favorite" for screen readers.

# Out of Scope

- A heart on list cards: a favorite is set on the program page, the player or the article page.
- Portability export/import does not carry favorites (documented limit).
- Name order for favorite articles: Articles stay newest first by the owner's ruling (spec 0010 FR-010).
