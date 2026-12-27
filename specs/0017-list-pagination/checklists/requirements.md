# Requirements checklist: Spec 0017 List pagination

Checked against the spec quality rules on 2026-12-24, after an independent review and a second hostile-reader pass, and again on 2026-12-25 after the owner's answers. 17 of 17 items pass. The spec stays a draft until the owner approves it.

## Content quality

- [x] No implementation detail. No language, framework, storage, address or code name. The design system document and earlier specs are named only as references.
- [x] Focused on user value, readable by a non-technical owner.
- [x] Sections that do not apply are removed. Clarifications holds the three answers of 2026-12-25; Deviations is empty.

## Requirement completeness

- [x] Every FR uses an EARS pattern with SHALL and an observable behavior (FR-001 to FR-035).
- [x] Every FR names its user stories. Every story (US1 to US11) has a priority reason, an independent test and at least three scenarios.
- [x] Every SC is measurable and can be checked without reading the code (SC-001 to SC-011 and SC-013).
- [x] User experience lists the flow, all states and the accessibility expectations, and each state names what covers it. No fixed design exists, and the spec says so.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized and failure inputs.
- [x] The key entity is listed (batch).
- [x] PRESERVED statements are present: PB-1 to PB-12, each checked against the current code.
- [x] Assumptions are listed (A1 to A13).
- [x] Scope is bounded by the table of lists in scope, with every screen that reads each list, and by Out of Scope.

## Readiness

- [x] 0 `[NEEDS CLARIFICATION]` markers.
- [x] No vague word without an observable, and no placeholder. "Stutter" is the owner's word; SC-001, SC-002, SC-004 and SC-013 give it numbers.
- [x] Terminology is consistent: list, batch, loaded part, card row, grouped view, choice list, picker, automatic loading, _Load more_, list pattern.
- [x] The Size rule is exceeded (35 FRs against 10), and Out of Scope records why the spec stays whole.
- [x] The cause of the present stutter is stated as not measured, and SC-001 measures it before anything changes.

## Notes

- The owner confirmed A6 (Back restores the filter, not the place) and A7 (breaking change without a transition period) on 2026-12-25.
- Assumptions that the owner has not confirmed: A5 (lists with content below them load through the button only), A11 (the program choice of the audio upload becomes searchable) and A13 (how the owner data set is spread, its covers and its tags).
- The repository keeps specs directly under `specs/`, so this spec follows that layout and not the `specs/changes/` layout of the spec contract.

## Findings of the second pass, fixed in place

- Lists that feed member and admin screens could have been split before the admin screens were ready: the table names every reader and the step, and US11 (P1) covers the admin side of the Library lists.
- "Confirmed by the success message" would have been invisible: most of today's messages reach only screen readers. FR-034 asks for a visible one.
- The audio upload offers all programs in a plain dropdown, which contradicts a bounded list: FR-029 and A11 make it searchable.
- An article batch that is newest first across categories would have split a category heading over batches: FR-033 sets the order for grouped views.
- "Not worse" had no rule for noise: the criteria now have fixed limits and use the median of five runs.

## Findings after the owner's counts, fixed in place

- The large data set held 120 articles and 120 sounds, fewer than the owner's 754 and 208. It is now larger than his instance in every count.
- SC-003 allowed 150 cards, almost all of his 173 programs. The limit is now 80.
- SC-001, SC-002, SC-004 and SC-013 looked at the Library only. They now include Articles, which shows more cards than the Library.
- 173 programs exceed the largest batch (100), which confirms FR-029 for the program picker and the audio upload. His categories (16, 19 and 12) fit in one batch, and FR-018 also covers more.
- FR-028 names one neighbor and not a whole order, so it holds for a program of any size.
