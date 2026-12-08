---
id: 0016-favorites
title: Favorite Programs and Name-Order Favorite Lists
status: shipped
capability: meditation
created: 2026-12-07
---

# Intent

Enable users to favorite programs alongside meditations, organizing favorites and library views into a consistent name order, and supporting per-user privacy and persistence.

# Terminology

- **Favorite Program**: A program explicitly marked as a favorite by a specific user.
- **Library Favorites View**: The Library screen view under the "Favorites" filter showing favorite programs on top and favorite meditations below, each with its own empty state.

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

# Functional Requirements

- **FR-001**: The system must persist per-user program favorites in the `meditation_program_favorites` table (`user_id`, `program_id`, `created_at`).
- **FR-002**: Endpoints `PUT /api/meditation/programs/{id}/favorite` and `DELETE /api/meditation/programs/{id}/favorite` must manage program favorites idempotently and return `404 Not Found` for unknown program IDs.
- **FR-003**: `GET /api/meditation/programs/favorites` must return the caller's favorite programs in name order.
- **FR-004**: Favorite meditation lists must follow name order.
- **FR-005**: Deleting a program must purge all associated program favorites. Deleting a user must purge all of their program favorites.
