# Requirements checklist — Spec 0010 Articles

Reviewed against the spec-quality checklist (hostile-reader pass, 2026-11-16). All items pass; no failing entries.

| # | Question | Result |
| --- | --- | --- |
| 1 | Every user story names its actor and outcome, with a priority and a priority reason. | Pass — 6 stories, all with actor, outcome, priority, reason. |
| 2 | Every story has an independent test and at least one Given/When/Then scenario. | Pass — each story has one independent test and 2–4 scenarios. |
| 3 | Requirements are in EARS form (When/While/Where … the system shall …). | Pass — FR-001…FR-018; two invariants (FR-008, FR-010) are stated as "shall" constraints, acceptable per EARS for unconditioned requirements. |
| 4 | Each requirement is testable as written, with no design or technology wording. | Pass — no library, schema, endpoint, or crate names; "markdown editor" appears as a product requirement the user themselves set. |
| 5 | Success criteria are measurable and traceable to requirements. | Pass — SC-1…SC-6 map to FR-005/006/010/011/012, FR-016, FR-003, FR-013, FR-007/018, FR-014. |
| 6 | Edge cases cover empty, failure, boundary, and adversarial input. | Pass — 7 cases including sanitization, oversize upload, concurrent edit, and delete-while-open. |
| 7 | Assumptions record every adopted default that a default could settle. | Pass — A1…A7, including the admin-authored model and the video-in-scope call. |
| 8 | Out of scope fences the change against scope creep and names what existing behavior is untouched. | Pass — 10 exclusions plus a closing "any change to existing capabilities" fence. |
| 9 | No requirement contradicts another; no story is unreachable from the intent. | Pass — reread after edits; FR-018 (media deleted on embed removal) is consistent with FR-017 and SC-5. |
| 10 | Size: the spec stays one coherent capability a single plan can deliver. | Pass — one module-shaped capability (categories + articles + media + reader); no split recommended. |

## Hostile-reader findings fixed in place

- FR-004 was a plain "system shall limit" statement; rewritten in When/refused form.
- Media left orphaned when an embed is removed from a body was unspecified; added scenario (US2) + FR-018.
- Large-library behavior was unfenced; excluded explicitly under Out of scope.
