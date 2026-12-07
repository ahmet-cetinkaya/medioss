# Performance

MediOSS measures its own speed on a fixed reference data set (spec 0013). This page lists what is measured, the targets, how to run it and the baseline taken before any performance change.

## Run it

```bash
export SESSION_SECRET="$(openssl rand -base64 32)"
make perf
```

`make perf` builds the release binary, starts a fresh instance with `MEDIOSS_PERF_TIMING=1`, tops it up to the reference data set and writes every measure to `.agents/qa/perf/results-<port>.json`. It is heavy: run it only when the machine is quiet (system load under 14, more than 6 GB free memory). Each time measure is the median of five runs. Server time (`api-*-p95`) is the 95th percentile of 200 calls per endpoint, read from the `Server-Timing` header; `api-*-client-p95` is the client-side time of the same calls, an upper bound.

## Reference data set

5 programs and 50 meditations, 1000 mood entries, 500 completions (history rows), 200 articles with 3 embedded images each, 20 sounds (built-in sounds plus uploads to reach 20; the built-in set has 11), 1 admin and 1 member. Counts are topped up, never reduced, so the seeded instance can hold a few more.

## What the measures mean

- **Interactive** is the first moment after navigation at which no region is loading and a Tab press moves focus to a control. Cold loads use an empty browser cache and a simulated 10 Mbit/s, 40 ms round-trip link.
- **First content** is the first moment a region shows its content or its empty state, unthrottled.
- **Mixer gain change** is the time from the key press on a mixer slider to the changed `volume` of an audio element, because a headless browser has no output device.
- **Transfer** counts bytes on the wire for the page, scripts, styles and fonts; API and media bytes are excluded.
- **Idle memory** is the resident plus swapped-out memory (`VmRSS` + `VmSwap` from `/proc/<pid>/status`) of a copy of the release binary one minute after it is healthy, so swapping cannot make the process look smaller.

## Results

The baseline was taken on `main` plus only the off-by-default `MEDIOSS_PERF_TIMING` switch, before any other change. "After" is the same run once compression and `no-store` were in. Headless Chromium, load under 14.

| Measure | Baseline | After | Target | Status |
| --- | --- | --- | --- | --- |
| `api-articles/articles-p95` | 0.58 ms | 0.6 ms | 100 ms | met |
| `api-articles/categories-p95` | 0.27 ms | 0.26 ms | 100 ms | met |
| `api-meditation/continue-p95` | 1.06 ms | 1.11 ms | 100 ms | met |
| `api-meditation/daily-suggestion-p95` | 0.56 ms | 0.65 ms | 100 ms | met |
| `api-meditation/favorites-p95` | 0.75 ms | 0.72 ms | 100 ms | met |
| `api-meditation/library-p95` | 4.89 ms | 5.26 ms | 100 ms | met |
| `api-meditation/library-filtered-p95` (tag filter, spec 0014; measured on a loaded machine) | n/a | 11.39 ms | 100 ms | met |
| `api-meditation/library-tags-p95` (tags offered to members, spec 0014) | n/a | 0.43 ms | 100 ms | met |
| `api-meditation/recent-programs-p95` | 1.14 ms | 1.15 ms | 100 ms | met |
| `api-meditation/statistics-p95` | 0.75 ms | 0.72 ms | 200 ms | met |
| `api-mood-p95` | 1.39 ms | 1.36 ms | 200 ms | met |
| `api-mood/statistics-p95` | 1.35 ms | 1.32 ms | 200 ms | met |
| `api-soundscape/mixes-p95` | 0.34 ms | 0.35 ms | 100 ms | met |
| `api-soundscape/sounds-p95` | 0.52 ms | 0.52 ms | 100 ms | met |
| `api-timeline-p95` | 21.25 ms | 22.9 ms | 100 ms | met |
| `first-content-articles` | 566 ms | 470 ms | 1500 ms | met |
| `first-content-history` | 304 ms | 301 ms | 1000 ms | met |
| `first-content-home` | 305 ms | 332 ms | 1500 ms | met |
| `first-content-library` | 308 ms | 306 ms | 1500 ms | met |
| `first-content-mood` | 317 ms | 318 ms | 1000 ms | met |
| `first-content-soundscape` | 225 ms | 288 ms | 1500 ms | met |
| `first-content-stats` | 216 ms | 306 ms | 1000 ms | met |
| `home-largest-js-signed-in` | 338.9 KB | 74.86 KB | 150 KB | met |
| `home-largest-js-signed-out` | 338.9 KB | 74.85 KB | 150 KB | met |
| `home-transfer-signed-in` | 661.28 KB | 208.23 KB | 350 KB | met |
| `home-transfer-signed-out` | 674.31 KB | 214.86 KB | 350 KB | met |
| `idle-memory` | 5.07 MB (RSS only) | 7.81 MB | 150 MB | met |
| `interactive-articles` | 932 ms | 558 ms | 3000 ms | met |
| `interactive-history` | 1057 ms | 431 ms | 3000 ms | met |
| `interactive-home` | 928 ms | 452 ms | 2500 ms | met |
| `interactive-library` | 934 ms | 916 ms | 3000 ms | met |
| `interactive-mood` | 940 ms | 447 ms | 3000 ms | met |
| `interactive-soundscape` | 985 ms | 456 ms | 3000 ms | met |
| `interactive-stats` | 934 ms | 425 ms | 3000 ms | met |
| `mixer-gain-change` | 32.5 ms | 27.9 ms | 100 ms | met |
| `play-to-audio` | 62 ms | 147 ms | 2000 ms | met |
| `startup-to-healthy` | 188 ms | 391 ms | 3000 ms | met |
| `warm-astro-downloads` | 0 count | 0 count | 0 count | met |

Before the change, only the Home transfer size and the largest script missed their targets, because the server sent static files uncompressed. Compression fixed both. Every other measure was already met by a wide margin and got no change (spec 0013, FR-012).

## Size gate in CI

`scripts/check-static-size.py` runs in the `web-ui` job after the build. It adds up the gzip size of the scripts and styles the Home page loads and fails when the total is over 350 KB or the largest script is over 150 KB (fonts are left out; `make perf` measures the real transfer). Run it by hand with `python3 scripts/check-static-size.py src/apps/web-ui/dist`.

## Cost of encrypting stored notes (spec 0015)

Mood notes, practice notes and mix names are sealed and opened on every read and write. Measured with `cargo test --release -p web-api --lib measure_the_cost -- --include-ignored --nocapture`, which lists 100 mood entries with a note of about 80 characters 200 times in a release build (95th percentile): 0.46 ms with sealed notes against 0.25 ms with plain ones, so about 0.2 ms more. The target is at most 5 ms more (SC-009). A debug build shows about 10 ms because the code runs unoptimized; judge only the release figure. The cipher is not the cost: the key of a member is kept in memory after the first read, so each note costs one decryption.

The one-time conversion on the first start of the release seals every note, mix name and avatar, then compacts the database file. The test `the_reference_data_set_converts_well_inside_the_time_budget` converts the reference set (1000 mood notes and 500 practice notes) and fails above 60 seconds (SC-005); a debug build alone converts four times that many values in about 45 seconds. An instance that is already converted pays nothing: the start only reads two markers.

## Notes on the guards

- The router tests in `src/apps/web-api/src/router.tests.rs` are the real guard for `Cache-Control: no-store` on pages. The sign-out Back e2e flow also passes when pages are cacheable, so it is not a guard for that header.
- API JSON responses are compressed as well, which goes beyond the static files FR-001 names. This is acceptable because the session cookie is `SameSite=Strict`, so a cross-site page cannot make a signed-in browser request the response and measure its compressed size.
- `scripts/check-static-size.py` fails when a file the Home page references is missing from the build, so the gate cannot pass without measuring it.
