# Accessibility audit (WCAG 2.1 AA)

This record lists what the accessibility audit checked, what it found and what changed. The checks run headless in the `a11y` Playwright project (`src/apps/web-ui/e2e/a11y/`) and in the `a11y` job of `.github/workflows/ci.yml`. The job fails the merge on any critical or serious violation.

## How it is checked

- **Automated scan.** axe-core runs with the tags `wcag2a`, `wcag2aa` and `wcag21aa` on every flow below, in English and in Turkish, on the populated (seeded) instance. A critical or serious violation fails the test. Every finding of any impact is also saved to the run evidence.
- **Keyboard.** `keyboard-and-preferences.e2e.ts` presses Tab through nine member screens and fails if a visible control is never focused or if focus is trapped. A radio group counts as one Tab stop, and its options move with the arrow keys. The same file opens a menu and a dialog by keyboard and checks that focus moves in, stays inside the dialog, and returns to the control on Escape.
- **Reflow.** At 320 CSS px wide, nine member screens do not scroll sideways.
- **Reduced motion and reduced transparency.** Both settings are emulated together. No element keeps a backdrop blur and no animation repeats forever, on Home, Library, Soundscape, Mood, Articles and the article reading view.

## Result per flow

| Flow | Scan (EN, TR) | Dialogs and sheets scanned | Keyboard walk |
| --- | --- | --- | --- |
| Login, forced password change | clean | none | scan only¹ |
| Home, Library, Program, Player, Soundscape, Mood, History, Statistics, Settings, About | clean | sign out, note delete, mix rename and delete, mood delete, avatar remove, account delete | all controls reached, no trap |
| Navigation shell | clean | More sheet (375 px), rail (768 px), bottom bar (375 px) | all controls reached, no trap |
| Articles list, article reading view | clean | none | all controls reached, no trap |
| Admin: users, soundscape, articles | clean | user disable and delete, category rename and delete, sound edit and delete, article category add, article delete, article editor (new, edit) | scan only² |

¹ The older keyboard suites in `e2e/extended/` are retired. Five of their nine stories no longer match the markup and fail on selectors, so they are not used as evidence here. ² The Tab walk covers member screens. The admin screens are covered by the scan, and by the dialog focus check on the shared dialog component.

## Findings

| Rule | Element | Impact | Language | Status |
| --- | --- | --- | --- | --- |
| backdrop blur kept under reduced transparency (FR-011) | sticky day header on Mood (`mood-entries-panel.svelte`) | not an axe rule | both | Fixed: the header is opaque and has no blur under `prefers-reduced-transparency: reduce`. |
| axe-core, any rule | all 72 scans | critical to minor | both | None reported. No critical, serious, moderate or minor violation was found, so no finding is accepted without a fix (FR-004, FR-008). |

## Regression guard

- **SC-5.** An unlabeled icon button was added to the app shell by hand. The scan failed with `button-name` (critical). The button was then removed.
- **SC-6.** The `a11y` project takes about 2.5 to 3.2 minutes on a developer machine, including the seed. This is too long for the default end-to-end run, so CI runs it as its own job, `a11y`, next to the other jobs.

## Not covered by this change

- Whether alternative text and link names are meaningful. Automated rules cannot judge this.
- Text contrast over article covers and the focus-indicator contrast, beyond what axe-core's contrast rule checks.
- 200 percent browser zoom. Reflow is checked at 320 CSS px only.
- A real screen reader. The checks are headless.
