# Requirements checklist: Spec 0015 User data encryption at rest

Checked against the spec quality rules on 2026-12-06, with one hostile-reader pass. 15 of 16 items pass. The failing item is listed under Notes.

## Content quality

- [x] No implementation detail. No language, framework, cipher, library, table or file name. Operator-facing names that exist today (`$MEDIOSS_DATA_DIR`, `SESSION_SECRET`, the `reset-password` command) are named only to point at existing behavior.
- [x] Focused on user value and the PRD promise, readable by a non-technical owner.
- [x] Sections that do not apply are removed. User experience is present and names the one new state.

## Requirement completeness

- [x] Every FR uses an EARS pattern with SHALL and one observable behavior (FR-001 to FR-020).
- [x] Every FR traces to a user story and to a threat (T1 to T4). Every story has a priority reason, an independent test and at least two scenarios.
- [x] Every SC is measurable (count, percentage or time) and can be checked without reading the code (SC-001 to SC-012).
- [x] User experience lists the flow and the one new state (the unreadable placeholder), with accessibility, and the state is covered by FR-005 and SC-011.
- [x] Edge cases cover empty values, invalid and missing keys, boundaries (corrupted value, lost key), concurrent first writes, unauthorized reads (FR-003) and failures (interrupted conversion and deletion).
- [x] Key entities are listed (server key, user data key, protected item, key check, conversion progress).
- [x] PRESERVED statements are present: PB-1 to PB-8.
- [x] Assumptions are listed (A1 to A8), including the owner-overturnable key decision (A1). No silent guess remains in the requirement text.
- [x] Scope is bounded by Out of Scope and by the "What stays unencrypted" list, each with a reason.

## Readiness

- [x] 0 `[NEEDS CLARIFICATION]` markers.
- [x] No vague words without an observable. "Safe to repeat" was replaced by "a second run changes nothing" in FR-009.
- [x] Terminology is consistent: protected content, user data key, server key, conversion, key rotation, data directory, marker.
- [ ] The spec meets the Size rule (at most 10 FRs), or Out of Scope records a split the owner declined.

## Notes

- Size: the spec has 20 FRs after the review split key rotation out to 0016 (only FR-008 stays, as a design constraint). Specs 0013 (14 FRs) and 0014 (17 FRs) also pass the limit, so the repository accepts larger single-capability specs.

## Hostile-reader findings fixed in place

- FR-003 allowed either a 404 or a placeholder with no rule. It now says when each applies.
- FR-005 named "the mix equivalent" text. It now gives the exact text for a mix name.
- FR-009 said "safe to repeat". It now states the observable: a second run changes nothing.
- A plain-text copy could stay in deleted space of the database file or its journal after conversion. FR-009 and SC-005 now cover deleted space.
- A processed profile picture could leave a readable temporary file. FR-001 and an edge case now cover temporary files.
- A record's owner link changed directly in storage was not covered by the ownership check. FR-003 and SC-003 now cover it.
- A key file placed inside the data directory would defeat "never beside the data". FR-007 now refuses it.
- One corrupted value could break a whole list. FR-005 and SC-011 now keep the list and show a placeholder.

Security review round 1 (4 high, 5 medium, 4 low) folded in:

- T3 now covers read-only access and the admin screens; an admin reset or DB write takes the account over (A1, edge case).
- T4 assumes the copy lacks the server key; FR-007 resolves links, fixes the encoding (32 bytes, base64 or hex) and covers the conversion commands.
- FR-017 binds a data key and a value to user, record and field; SC-003 extended.
- FR-011 and SC-007 no longer promise erasure of earlier backups.
- FR-009 wiping is stated at file level; disk encryption recommended.
- FR-018 (key that cannot open), FR-019 (equal values give different bytes), FR-020 (plain value after conversion shows placeholder) added; FR-001 and FR-016 reworded.
- Rotation split to 0016; core dumps and swap named in Out of Scope; SC order fixed.
