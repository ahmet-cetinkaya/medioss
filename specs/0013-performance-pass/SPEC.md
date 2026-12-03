---
title: Performance pass
id: 0013-performance-pass
status: shipped
approved_by: project lead (standing rule: reviewer PASS makes a spec plannable; targets accepted provisionally)
approved_at: 2026-12-03
capability: performance
created: 2026-12-03
plan:
supersedes:
---

# Spec 0013 — Performance pass

## Intent

`docs/PRD.md` sets four performance goals (playback starts within 2 seconds, mixer changes under 100 ms, Mood loads 1000 entries within 1 second, startup under 3 seconds). Nothing measures them, so nobody knows whether they hold, and spec 0010 (articles) and spec 0011 (accessibility) added screens and tests since. One fact is already known: the server sends its static files uncompressed (`tower-http` is built with `fs`, `limit` and `set-header` only), and the built UI ships about 1.0 MB of JavaScript (about 0.3 MB gzip) and 69 KB of CSS. This change measures the app on a fixed procedure, sets numeric targets, fixes what misses them, and keeps the measures in a repeatable check so a regression shows.

## Terminology

- **Measure** — one named number, taken by one fixed procedure on a fixed data set and machine class.
- **Target** — the limit a measure must meet. A measure is _met_ when its median of five runs is at or below the target; a measure that is itself a percentile (SC-4) is taken from one run of at least 200 calls and is met when that percentile is at or below the target.
- **Reference data set** — the seeded instance used for every run: 1 admin, 1 member, 50 meditations in 5 programs, 1000 mood entries, 500 history rows, 200 articles with 3 embedded images each, and 20 built-in sounds.
- **Interactive** — the first moment after navigation at which the screen's main region has rendered its content (its region state is not loading) and a Tab press moves focus to a control, measured in the page with the Performance API and a state check. **First content** (SC-3) is the earlier moment the first row or empty state is visible.
- **Cold load** — first visit with an empty browser cache. **Warm load** — a reload with a populated cache.
- **Reference machine** — a developer laptop-class machine with 4 CPU cores and no other heavy load. Headless Chromium, no network throttling unless a measure says so.

## User Stories

### US1 — Pages open quickly (Priority: P1)

As a member on a home server or a small VPS, I want each screen to appear and become usable fast, so that opening the app does not feel like waiting.

Priority reason: every visit starts with a page load, and uncompressed static files are the largest known cost.

**Independent test:** run the load measures on the reference data set and compare them with the targets.

- **Given** a cold load of Home over a simulated 10 Mbit/s, 40 ms round-trip link, **when** the page loads, **then** its transfer size and time to interactive meet the targets (FR-001, FR-002).
- **Given** a warm load of any screen, **when** the page loads, **then** no file under `/_astro/` is downloaded again; the HTML page itself is revalidated and may be re-sent (FR-003).

### US2 — Data screens stay fast with a lot of data (Priority: P1)

As a long-time user, I want Mood, History, Statistics and Articles to load as quickly with years of data as with a little, so that the app does not slow down the longer I use it.

Priority reason: the PRD names this goal for Mood, and the other screens read the same kind of growing lists.

**Independent test:** load each screen on the reference data set and record the time from navigation to the first rendered row.

- **Given** the reference data set, **when** a member opens Mood, History, Statistics or Articles, **then** each shows its first content within its target (FR-004).
- **Given** the same screens, **when** the API is called directly, **then** each response meets its server time target (FR-005).

### US3 — Playback and the mixer respond at once (Priority: P1)

As a member, I want Play to start the sound and the mixer to follow my slider, so that the practice is not interrupted.

Priority reason: these are the core interactions, and the PRD fixes their limits.

**Independent test:** start a meditation with a background mix in headless Chromium, and time Play to the first played audio frame and a mixer slider change to the changed gain.

- **Given** a meditation and a mix, **when** the member presses Play, **then** audio plays within the target (FR-006).
- **Given** the mixer, **when** the member moves a volume slider, **then** the gain changes within the target (FR-007).

### US4 — The server starts and idles cheaply (Priority: P2)

As an operator on a small machine, I want the app to start fast and stay small in memory, so that it fits next to other services.

Priority reason: operators run MediOSS on shared hosts, but a slow start is a one-time cost.

**Independent test:** start the release binary on an empty and on the reference data set, and record the time to the first healthy response and the memory after one minute idle.

- **Given** the reference data set, **when** the binary starts, **then** `/api/health` answers within the target (FR-008).

### US5 — A regression shows up (Priority: P2)

As a maintainer, I want the measures to run on demand with one command and the static-size measures to run in CI, so that a later change that makes the app slower is seen before it ships.

Priority reason: without it the gains decay.

**Independent test:** import a 200 KB module into a page's script by hand, run the check, and confirm it fails.

- **Given** a change that raises a static-size measure over its target, **when** CI runs, **then** the run fails and names the measure (FR-010).

## Functional Requirements

- **FR-001** WHEN a static file is served and the browser accepts gzip or brotli THE SYSTEM SHALL send it compressed, except media and already-compressed files.
- **FR-002** THE SYSTEM SHALL meet the load targets in SC-1 and SC-2 on a cold load of each screen, where _interactive_ is as defined in Terminology.
- **FR-003** WHEN a file under `/_astro/` is requested again THE SYSTEM SHALL let the browser reuse it without a request (immutable cache, already in place; the measure confirms it).
- **FR-004** THE SYSTEM SHALL meet the screen targets in SC-3 on the reference data set.
- **FR-005** THE SYSTEM SHALL answer each API call listed in SC-4 within its server time target on the reference data set.
- **FR-013** WHERE the operator sets `MEDIOSS_COMPRESSION=off` THE SYSTEM SHALL send static files uncompressed, and a response that already carries a `Content-Encoding` SHALL NOT be compressed again.
- **FR-014** WHEN a user signs out THE SYSTEM SHALL NOT let the browser show that user's data from a cache to the next visitor: API responses are sent with `Cache-Control: no-store` and only files under `/_astro/` are cached.
- **FR-006** THE SYSTEM SHALL start playback within SC-5 of pressing Play.
- **FR-007** THE SYSTEM SHALL apply a mixer volume change within SC-6.
- **FR-008** THE SYSTEM SHALL meet the startup and memory targets in SC-7.
- **FR-009** THE SYSTEM SHALL provide one command that runs every measure on a freshly seeded reference data set and writes the numbers to a file.
- **FR-010** WHEN the built UI exceeds a static-size target (SC-1) THE SYSTEM SHALL fail the continuous integration run.
- **FR-011** WHERE a fix trades behavior for speed THE SYSTEM SHALL keep every existing end-to-end and accessibility test passing and keep the Content-Security-Policy intact.
- **FR-012** WHEN a measure is already met before any change THE SYSTEM SHALL record it as met and change nothing for it.

## User Experience

none beyond load and response time. No screen, text or control changes. Compression and caching are visible only in the browser's network panel.

## Key Entities

- **Measure result** — name, value, unit, target, date and the commit it was taken at, in one JSON file per run.
- **Reference data set** — a seed script and its fixed counts (see Terminology).

## Success Criteria

Targets are proposals. The first task records the baseline for each; the owner confirms or changes a target before the plan starts, because a target the baseline already meets is not a goal and one it misses by 10x may need a different fix.

- **SC-1** Cold-load static transfer of Home, signed in and signed out, is at most 350 KB (HTML, CSS, JavaScript and fonts; API and media bytes are excluded; today about 0.3 MB of JavaScript plus HTML and CSS, so this mainly proves compression is on and nothing grows), and the largest single JavaScript file is at most 150 KB gzip.
- **SC-2** Cold load of Home on the simulated link reaches interactive within 2.5 s; Library, Soundscape, Mood, History, Statistics and Articles within 3 s.
- **SC-3** First content on the reference data set within 1 s for Mood (PRD), History and Statistics, and 1.5 s for Articles and Library.
- **SC-4** Server time on the reference data set, 95th percentile over at least 200 calls per endpoint: 100 ms or less for `GET /api/meditation/library`, `/api/meditation/recent-programs`, `/api/meditation/continue`, `/api/meditation/daily-suggestion`, `/api/meditation/favorites`, `/api/timeline`, `/api/articles/articles`, `/api/articles/categories`, `/api/soundscape/sounds` and `/api/soundscape/mixes`; 200 ms or less for `GET /api/mood`, `/api/mood/statistics` and `/api/meditation/statistics`.
- **SC-5** Play to first audio frame within 2 s (PRD), warm cache.
- **SC-6** Mixer slider input to the changed gain within 100 ms (PRD).
- **SC-7** Release binary starts to a healthy `/api/health` within 3 s on the reference data set (PRD); resident memory after one minute idle is at most 150 MB.
- **SC-8** One command produces all numbers in a JSON file, and CI runs the static-size measures (SC-1) on every pull request.
- **SC-10** Compression is on by default, `MEDIOSS_COMPRESSION=off` turns it off, and a response with a `Content-Encoding` is not compressed twice (each checked once and recorded). After sign-out, no API response is cacheable and no signed-in data is served from a cache.
- **SC-9** The full end-to-end suite and the accessibility scan pass after the changes, with no Content-Security-Policy violation.

## Edge Cases

- Timing is noisy: each time measure takes the median of five runs (percentile measures follow Terminology), and a run that overlaps another heavy job is discarded. Heavy runs wait for system load under 14 and free memory above 6 GB.
- A proxy in front of the app may compress already: FR-013 covers double compression and the operator switch.
- Range requests for media (seek in a long audio file) must keep working with compression on; media files are not compressed.
- A browser cache must not show another user's data after sign-out: FR-014.
- The reference data set differs from a real instance: the targets are about the shape (list size), not about a specific machine.

## Assumptions

- The reference machine class and the 10 Mbit/s, 40 ms link are defaults, chosen to match a home connection to a small server; the owner may change them with the targets.
- Mixer latency is measured at the audio-graph gain, not at the speaker, because headless Chromium has no output device.
- Chromium only. Firefox and Safari timings are out of scope.
- SQLite stays; no database engine change.

## Out of Scope

- Per-user quotas and admin insight (parked by the owner).
- A new frontend framework, a service worker or offline mode.
- Image resizing or transcoding of uploaded media beyond what exists.
- Load testing for many concurrent users; the target is one household or a small group.
- Real-user monitoring or any telemetry sent off the machine.

## Clarifications

_None yet._

Approved after the independent review passed at commit 47ecf4b (the numeric targets were accepted provisionally by the project lead; targets the baseline shows unrealistic come back with the measured number).

## Deviations

- **US5 (a 200 KB module).** The scenario names "a 200 KB module" as the regression the check must catch. The built UI's gzip Home transfer is about 161 KB against the 350 KB limit, and 200 KB of script compresses to well under 190 KB, so such a module may still pass. The check is exact about the limits (SC-1), and the recorded fail case uses a 300 KB incompressible module, which makes both limits fail (457 KB total, 296 KB largest script). The intent (a size regression fails CI) holds; the literal number was an estimate.
- **SC-1 and fonts.** The CI check counts gzip size of the page, scripts and styles it loads, and leaves fonts out (a browser downloads only the subsets in use, and gzip does not shrink them). The perf run (`make perf`) measures the real transfer including fonts.
- **SC-7 and swap.** Idle memory is the resident plus swapped-out memory (`VmRSS` + `VmSwap`), not resident memory alone, so a swapped process cannot meet the limit by luck. The first baseline used RSS only (5 MB); the measure now reports the sum (about 8 MB).
