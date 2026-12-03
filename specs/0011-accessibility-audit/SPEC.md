---
title: Accessibility audit
id: 0011-accessibility-audit
status: approved
capability: accessibility
created: 2026-12-03
plan:
supersedes:
---

# Spec 0011 — Accessibility audit

## Intent

MediOSS commits to WCAG 2.1 AA (`docs/DESIGN_SYSTEM.md` section 8, spec 0009 US6). Spec 0009 delivered that for the screens that existed then, and its automated scan (`e2e/extended/a11y.e2e.ts`) was retired from the default test run, so nothing now stops a regression. Articles (spec 0010) added a Markdown editor, a reading view, media players and new dialogs after that audit, and no scan or keyboard check covers them. This change audits every screen against WCAG 2.1 AA with an automated scan and a scripted keyboard walkthrough, fixes what it finds, and keeps the scan in a merge-gating check so the result holds.

## Terminology

- **Flow** — one screen, with the dialogs, menus and states it can show (empty, loading, error, populated).
- **Violation** — a failed WCAG 2.1 A or AA success criterion found by the scan or the walkthrough. The scan's impact levels are _critical_, _serious_, _moderate_ and _minor_.
- **Walkthrough** — a scripted, keyboard-only pass over a flow: reach every control with Tab and Shift+Tab, operate it with Enter, Space or arrow keys, and leave every dialog and menu with Escape.

## User Stories

### US1 — Read and manage articles without a mouse (Priority: P1)

As a keyboard or screen-reader user, I want to browse and read articles, and as an administrator I want to write them, so that the newest feature is usable by everyone.

Priority reason: Articles shipped after the last audit and have never been scanned. The editor (a text area with a live preview, file pickers, cover and embed controls) and the reading view (embedded audio and video) carry the most new interaction.

**Independent test:** run the scan and the walkthrough on the article list, an article with image, audio and video, the admin article list, the editor, and the category and delete dialogs.

- **Given** the article list, **when** a keyboard user tabs through it, **then** category filters, the search field and every article link are reachable in reading order, and the selected category is announced as selected.
- **Given** an article with embedded media, **when** the reading view is scanned, **then** images have text alternatives (the Markdown alt text, or marked decorative when empty) and audio and video controls are keyboard operable.
- **Given** the editor, **when** an administrator uses only the keyboard, **then** every field, the upload buttons, the cover chooser and Save and Cancel are reachable and operable, and an upload failure or save failure is announced without moving focus away from the editor.
- **Given** a category or delete confirmation dialog, **when** it opens, **then** focus moves into it, stays inside while it is open, and returns to the control that opened it on close, and Escape closes it.

### US2 — Every other screen holds the standard (Priority: P1)

As any user, I want each existing screen to meet WCAG 2.1 AA today, so that the commitment in the design system is a fact and not a statement.

Priority reason: the old scan was retired from the default run, so drift since spec 0009 is unmeasured.

**Independent test:** run the scan on every flow in the flow list (Functional Requirements, Scope) in English and Turkish, and the walkthrough on each.

- **Given** any flow in either interface language, **when** the scan runs, **then** it reports no critical or serious violation.
- **Given** any flow, **when** the scan runs, **then** it reports no moderate or minor violation, or each remaining one is recorded with a reason (FR-008).
- **Given** a flow with a dialog, menu or popover, **when** the walkthrough opens it, **then** it follows the focus rules of US1's last scenario.

### US3 — The audit result stays true (Priority: P2)

As a maintainer, I want the scan to run on every change, so that a change that breaks accessibility fails before it merges.

Priority reason: without it the fixes decay, which is what happened after spec 0009.

**Independent test:** introduce a known violation (an unlabeled icon button) in a scanned flow and confirm the FR-012 run or step fails; remove it and confirm the run passes.

- **Given** the FR-012 run or step, **when** it finishes, **then** every flow in scope has been scanned in both languages.
- **Given** a change that adds a critical or serious violation to a scanned flow, **when** the FR-012 run or step executes, **then** it fails and names the rule and the element.

## Functional Requirements

### Scope

The flows in scope are: setup, login, forced password change, home, library (including search and the program view), player, soundscape, mood, history, statistics, settings (including its dialogs), about, articles list, article reading view, admin (users, meditations, soundscape, articles sections, and every admin dialog), and the navigation shell (sidebar, rail, bottom bar, account menu) in each of its three layouts.

### Audit

- **FR-001** THE SYSTEM SHALL have every flow in scope scanned for WCAG 2.0 A, 2.0 AA and 2.1 AA rule violations, in English and in Turkish, in the populated state and, where the flow has one, the empty and error states.
- **FR-002** _(audit deliverable)_ Every flow in scope is walked by keyboard alone, and the audit record states for each flow that all controls were reachable, operable and left no focus trap.
- **FR-003** _(audit deliverable)_ The audit record lists the result per flow (rule, element, impact, status), so a reviewer can see what was found and what changed.

### Remediation

- **FR-004** WHEN a scan reports a critical or serious violation THE SYSTEM SHALL be changed so the violation no longer occurs.
- **FR-005** WHEN a dialog, menu or popover opens THE SYSTEM SHALL move focus into it, keep focus inside a modal one, close it on Escape, and return focus to the control that opened it.
- **FR-006** THE SYSTEM SHALL give every control an accessible name in the active interface language, every image a text alternative or a decorative marking, and every form field a programmatic label.
- **FR-007** WHEN content changes without a page load (a saved article, an upload result, a form error, a new search result count) THE SYSTEM SHALL announce the change to assistive technology without moving focus.
- **FR-008** _(audit deliverable)_ A moderate or minor violation that is not fixed appears in the audit record (FR-003) with its rule, element and a reason.
- **FR-009** THE SYSTEM SHALL keep text contrast at or above 4.5:1 (3:1 for large text) and the boundaries of controls and focus indicators at or above 3:1, measured against the real composited background, including text over article covers.
- **FR-010** WHEN the page is zoomed to 200 percent or the viewport is 320 CSS px wide THE SYSTEM SHALL keep all content and functions available without two-dimensional scrolling, except the article body where wide content (tables, code) may scroll inside its own region.
- **FR-011** THE SYSTEM SHALL honour the user's reduced-motion and reduced-transparency settings in every flow in scope, including the article reading view. Reduced motion is emulated headless with Playwright's `emulateMedia`; reduced transparency, which `emulateMedia` lacks, is emulated through the Chromium DevTools Protocol call `Emulation.setEmulatedMedia` with the `prefers-reduced-transparency` feature (the repository's `e2e/support/reduced-transparency.ts` already does this).

### Regression guard

- **FR-012** THE SYSTEM SHALL run the scan over every flow in scope, either in the default end-to-end run or in a step of the same continuous integration workflow that gates the merge, and fail that run or step on a critical or serious violation.
- **FR-013** THE SYSTEM SHALL scan each flow in both interface languages in the run or step that FR-012 names.

### Preserved behavior

- **PB-1** The visual design, navigation structure and every existing user-visible behavior stay as shipped by specs 0009 and 0010 except where a remediation requires a change.
- **PB-2** The end-to-end suite stays headless and never opens a window on the user's desktop.

## User Experience

Remediation keeps the Soft Glass look. Visible changes are limited to focus rings, contrast adjustments of text and indicators, accessible names, live-region announcements and landmark or heading corrections. Where a contrast fix needs a token change, the token in `docs/DESIGN_SYSTEM.md` and `global.css` changes once and every screen follows. There are no new screens.

## Key Entities

- **Audit record** — a file per flow (or one table) listing rule, element, impact, status (fixed, accepted with reason) and the language it was found in. It lives with the change's evidence, not in the product.

## Success Criteria

- **SC-1** The scan reports 0 critical and 0 serious violations on every flow in scope, in both languages.
- **SC-2** The walkthrough completes on every flow in scope with no unreachable control and no focus trap.
- **SC-3** Every remaining moderate or minor violation is in the audit record with a reason.
- **SC-4** Contrast measured on each text style and each indicator style over its worst-case background meets FR-009.
- **SC-5** The FR-012 run or step fails when an unlabeled icon button is added to a scanned flow (checked once by hand and recorded).
- **SC-6** The scan's added run time is recorded, and the plan picks the default run or the separate gating step (FR-012) with that time as the reason.

## Edge Cases

- A flow that needs data (articles with media, a program with sessions) is scanned against the seeded instance, not an empty one, so populated markup is checked.
- A scan finding inside a vendored third-party component is fixed in the app's usage or wrapper when possible; otherwise it is accepted with a reason (FR-008).
- Automated rules cannot judge whether an alternative text is meaningful; the walkthrough records a human check of alt text and link names on the article and library flows.
- Content authored by administrators (article bodies) can contain inaccessible markup such as an image with no alt text. The reading view still scans clean for the app's own markup, and the editor is not required to enforce alt text in this change.
- Turkish strings are longer in places; the 320 px and 200 percent checks run in Turkish too.

## Assumptions

- **A1** The scan engine is axe-core through `@axe-core/playwright`, already a development dependency, limited to the WCAG 2.0 A, 2.0 AA and 2.1 AA rule tags. No new dependency is needed.
- **A2** Automated scanning finds only part of WCAG failures, so the keyboard walkthrough is part of the audit and a pass of the scan alone is not a conformance claim.
- **A3** A real screen-reader pass (NVDA, VoiceOver, TalkBack) cannot run headless. It is recorded as a manual follow-up for the owner and is not a gate for this change.
- **A4** Flow order, by risk: articles (new, never scanned), admin (largest surface and most dialogs), then the member flows, then the shell. Remediation may land in more than one change in that order; each landing keeps the scan green for the flows it covers.
- **A5** Moderate and minor findings are fixed when cheap; otherwise accepted with a reason. Critical and serious are always fixed.
- **A6** WCAG 2.2 criteria are not targeted; the commitment in the design system is 2.1 AA.

## Out of Scope

- A conformance statement or VPAT.
- Manual screen-reader testing on real devices (A3).
- WCAG AAA criteria and WCAG 2.2 additions.
- Captions or transcripts for article media; authors supply media, and the app only needs to play it with operable controls.
- Forcing authors to write alt text in the article editor.
- Any redesign beyond what a violation requires.

## Clarifications

_None yet._

Approved after the independent review passed at commit 978f8cb.

## Amendment — gap closure

The first delivery left five gaps against FR-001 to FR-013. This change closes them and records what stays open.

- **Closed.** The setup page and its status-error state are scanned in both languages. Empty and error states are scanned. The Tab walk covers the four admin screens. Reflow is checked at 320 and 640 CSS px in both languages for member and admin screens. The five stale keyboard stories (US2, US3, US5, US6, US7) are repaired and moved from `e2e/extended/` into the `a11y` project, so CI runs them.
- **Accepted gaps.** (1) Empty states are scanned in English only, which is narrower than FR-013's both-languages rule; the text differs but the markup does not. (2) 640 CSS px at a 1280 px window stands in for 200 percent zoom, because headless Chromium has no zoom control. (3) Empty and error states are scanned but not walked by keyboard.
- **Finding.** The repaired US3 story found that Play by keyboard dropped focus to the page, because the player moves its controls to the page body while it plays. Focus now stays on the pressed control.
