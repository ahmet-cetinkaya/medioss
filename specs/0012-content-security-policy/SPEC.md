---
title: Content Security Policy
id: 0012-content-security-policy
status: approved
capability: security-headers
created: 2026-12-03
plan:
supersedes:
---

# Spec 0012 — Content Security Policy

## Intent

MediOSS shows content that people write: article bodies (Markdown with embedded images, audio and video), program and mix names, notes and profile text. The server already sanitizes article bodies and sends `X-Content-Type-Options: nosniff`, but it sends no Content-Security-Policy. If a sanitizer gap or a future bug lets markup through, nothing in the browser limits what that markup can run or load. A policy that allows only the app's own scripts, styles, media and connections turns such a bug from a script injection into a blocked request. This change adds that policy, without changing what users see or do.

## Terminology

- **Policy** — the value of the `Content-Security-Policy` response header.
- **Page response** — a response that carries an HTML page (every route that serves a built page, including the fallback pages for `/articles/<id>/` and `/player/<id>/`).
- **Violation** — the browser blocking a script, style, image, media file, frame or connection because the policy does not allow it. A violation shows in the browser console.
- **Report-only** — the header `Content-Security-Policy-Report-Only`: the browser reports violations in the console but blocks nothing.

## User Stories

### US1 — Injected script cannot run (Priority: P1)

As an operator running MediOSS for a family or a small group, I want the browser to refuse any script the app did not ship, so that an injected `<script>` or inline event handler in an article or a text field does nothing.

Priority reason: this is the whole point of the change. Without it the feature gives no protection.

**Independent test:** in a real browser, open a page and run an inline script, an `onerror` handler and a script from another origin; confirm each is blocked and the console reports a violation.

- **Given** any page of the app, **when** markup with an inline script or an inline event handler is inserted into the page, **then** the browser blocks it and reports a violation (FR-001, FR-002).
- **Given** a page, **when** a script is requested from another origin, **then** the browser blocks it (FR-001).

### US2 — The app works exactly as before (Priority: P1)

As any user, I want every screen to work as it does today, so that the protection costs me nothing.

Priority reason: a policy that breaks sign-in, the player, the mixer or articles would be reverted at once.

**Independent test:** run the full end-to-end suite and the accessibility scan against the app with the policy enabled; confirm no test fails and no violation is reported in the console during any flow.

- **Given** the policy is on, **when** a user signs in, plays a meditation with a background mix, records a mood, reads an article with an embedded image, audio and video, and uses the admin screens, **then** every step works and no violation is reported (FR-003, FR-004).
- **Given** the language switcher, **when** the user changes language, **then** the page keeps working with no violation (FR-003).

### US3 — Operators can see and tune the policy (Priority: P2)

As an operator, I want to know what the policy is and be able to relax it for my setup, so that a reverse proxy, a CDN or a different media host does not lock me out.

Priority reason: operators run MediOSS behind different proxies; a fixed policy that cannot be adjusted would force them to strip the header.

**Independent test:** read the deployment docs, start the app in report-only mode, trigger a violation, and confirm the page still works while the console reports it.

- **Given** the operator sets the policy mode to report-only, **when** a violation occurs, **then** nothing is blocked and the console reports it (FR-007).
- **Given** the documentation, **when** an operator reads it, **then** it states the policy, how to switch it to report-only or off, and what it protects (FR-008).

## Functional Requirements

### Policy

- **FR-001** THE SYSTEM SHALL send a `Content-Security-Policy` header on every page response that allows scripts only from the app's own origin and from inline scripts the app itself ships, and allows no `eval`-style code and no script from another origin.
- **FR-002** THE SYSTEM SHALL NOT allow arbitrary inline scripts or inline event handlers: an inline script runs only if the app shipped it.
- **FR-003** THE SYSTEM SHALL allow the styles, fonts, audio, video and network connections the app needs from its own origin, and `data:` and `blob:` sources only where a flow needs them, so that every flow works with no violation (US2). Images are the one exception: they may also load from any `https:` source, so that articles with linked remote images keep working. Scripts, connections and frames stay limited to the app's own origin. Styles are limited to the app's own origin and inline styles: the app sets style attributes at run time (for example sizes and grid positions in the statistics and mood screens), and a hash cannot cover a style attribute, so inline styles are allowed for styles only. This is a deliberate limit, because injected styles cannot run script, although they can still change the look and, with remote images allowed, can send page data to an `https:` host. The documentation says so (FR-008).
- **FR-004** THE SYSTEM SHALL keep the article reading view working: embedded images, audio and video that the app serves from its own authenticated routes load and play.
- **FR-005** THE SYSTEM SHALL forbid the app from being shown inside another site's frame, forbid plugins and `<base>` rewriting, and limit form posts to its own origin.
- **FR-006** WHEN a response is not a page (a JSON API reply, a media file, an immutable asset) THE SYSTEM SHALL still send `X-Content-Type-Options: nosniff` as today, and MAY send the policy header on it.

### Operation

- **FR-007** THE SYSTEM SHALL let the operator choose the policy mode with one setting: enforced (the default), report-only, or off. An unknown value stops the app at start with a clear error.
- **FR-008** THE SYSTEM SHALL document the policy, the setting, and how to relax one directive in the deployment documentation. The documentation also states two limits: that a linked remote `https:` image tells its host the reader's IP address and reading time, and that inline styles are allowed.

### Regression guard

- **FR-009** THE SYSTEM SHALL fail the continuous integration run when a page response has no policy header, or when the end-to-end run reports a violation in the console on any scanned flow.

### Preserved behavior

- **PB-1** The visual design, navigation, and every user-visible behavior stay as shipped.
- **PB-2** The `X-Content-Type-Options` header, the cache headers, the session cookie and the origin check on state-changing routes keep their current behavior.
- **PB-3** The end-to-end suite stays headless and never opens a window on the user's desktop.

## User Experience

none — no user interface. A blocked request shows only in the browser console. The documentation in FR-008 is the one operator-facing surface.

## Key Entities

- **Policy mode** — one of enforced, report-only, off. Set by the operator; enforced by default.

## Success Criteria

- **SC-1** On every page response, the `Content-Security-Policy` header is present and allows no script source other than the app's own origin and the inline scripts the app ships.
- **SC-2** Inserting an inline script, an inline event handler and a cross-origin script into any page is blocked and reported.
- **SC-3** The full end-to-end suite and the accessibility scan pass with the policy enforced, and the console shows no violation during any flow.
- **SC-4** Switching the mode to report-only stops all blocking, and off removes the header; both are checked once and recorded.
- **SC-5** A page that the app builds with a new inline script that the policy does not cover fails the continuous integration run (checked once by hand and recorded).

## Edge Cases

- The app's own inline bootstrap scripts (language boot, island loader) are static text per build; their allowance must survive a rebuild without a manual edit.
- Article bodies are sanitized Markdown. The reading view may contain `<img>`, `<audio>` and `<video>` that point at the app's own media routes; images that an author links from an `https:` address still load, because the policy allows them (FR-003). Remote audio and video are not allowed; they must be uploaded. The documentation says so.
- A reverse proxy that serves the app on another host or port keeps working, because "own origin" is relative to the page, not a fixed host.
- The sources the app needs beyond its own origin are: `data:` images (an inline SVG in the support dialog's heart shape and the icon preview) and `blob:` images (the sound icon picker previews a chosen file). The app uses no WebSocket, no WebAssembly and no web worker; if one is added, a same-origin WebSocket is allowed and the others need a spec change. The plan lists every source it allows and why.
- The setup page and the login page are page responses and carry the policy like any other.
- A browser that ignores CSP shows the app as it does today; the policy adds protection and never removes it.

## Assumptions

- The app stays one origin serving the API and the pages, with no third-party script, font, analytics or CDN.
- Enforced is the right default because the app loads nothing from outside its origin; operators who proxy additional resources use the setting or relax a directive.
- Violation reporting to a server endpoint is not needed; the browser console is enough for a self-hosted app.
- HTTP Strict Transport Security and the other security headers are the reverse proxy's job and are not part of this change.

## Out of Scope

- A report endpoint (`report-uri`, `report-to`) and violation storage.
- `Strict-Transport-Security`, `Referrer-Policy`, `Permissions-Policy` and other headers beyond what FR-005 needs.
- Nonce-per-request policies for third-party scripts the app does not have.
- Blocking remote images in articles (they stay allowed; see FR-003).
- Changing the article sanitizer.

## Clarifications

- 2026-12-03 (owner decision): enforced is the default and report-only is the escape setting; remote `https:` images in articles stay allowed so existing articles keep working, and everything else stays strict; the policy header on non-page responses is optional (FR-006).

Approved after the independent review passed at commit 99518cd.

## Deviations

- **SC-5** asks CI to fail when a build adds an inline script that the policy does not cover. The policy lists the hashes of the inline scripts in the built pages (read at start, so a rebuild needs no edit; see Edge Cases), so a script added at build time is covered by design and does not fail. What does fail CI is a script that is not in a built page: the end-to-end run injects an inline script, an inline handler and a foreign script at run time and requires the browser to block and report them, and every end-to-end test fails on any violation in the console (FR-009). The criterion is met in its intent (an unshipped script cannot run), not in its wording.
