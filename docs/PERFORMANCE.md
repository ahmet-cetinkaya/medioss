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
- **Idle memory** is the resident memory (`ps` RSS) of a copy of the release binary one minute after it is healthy. The system was under memory pressure, and the process can be partly swapped out, so read it as a lower bound.

## Baseline

Taken on `main` plus only the off-by-default `MEDIOSS_PERF_TIMING` switch, before any other change. Headless Chromium, load under 14.

| Measure                               | Value     | Target  | Status     |
| ------------------------------------- | --------- | ------- | ---------- |
| `api-articles/articles-p95`           | 0.58 ms   | 100 ms  | met        |
| `api-articles/categories-p95`         | 0.27 ms   | 100 ms  | met        |
| `api-meditation/continue-p95`         | 1.06 ms   | 100 ms  | met        |
| `api-meditation/daily-suggestion-p95` | 0.56 ms   | 100 ms  | met        |
| `api-meditation/favorites-p95`        | 0.75 ms   | 100 ms  | met        |
| `api-meditation/library-p95`          | 4.89 ms   | 100 ms  | met        |
| `api-meditation/recent-programs-p95`  | 1.14 ms   | 100 ms  | met        |
| `api-meditation/statistics-p95`       | 0.75 ms   | 200 ms  | met        |
| `api-mood-p95`                        | 1.39 ms   | 200 ms  | met        |
| `api-mood/statistics-p95`             | 1.35 ms   | 200 ms  | met        |
| `api-soundscape/mixes-p95`            | 0.34 ms   | 100 ms  | met        |
| `api-soundscape/sounds-p95`           | 0.52 ms   | 100 ms  | met        |
| `api-timeline-p95`                    | 21.25 ms  | 100 ms  | met        |
| `first-content-articles`              | 566 ms    | 1500 ms | met        |
| `first-content-history`               | 304 ms    | 1000 ms | met        |
| `first-content-home`                  | 305 ms    | 1500 ms | met        |
| `first-content-library`               | 308 ms    | 1500 ms | met        |
| `first-content-mood`                  | 317 ms    | 1000 ms | met        |
| `first-content-soundscape`            | 225 ms    | 1500 ms | met        |
| `first-content-stats`                 | 216 ms    | 1000 ms | met        |
| `home-largest-js-signed-in`           | 338.9 KB  | 150 KB  | **missed** |
| `home-largest-js-signed-out`          | 338.9 KB  | 150 KB  | **missed** |
| `home-transfer-signed-in`             | 661.28 KB | 350 KB  | **missed** |
| `home-transfer-signed-out`            | 674.31 KB | 350 KB  | **missed** |
| `idle-rss`                            | 5.07 MB   | 150 MB  | met        |
| `interactive-articles`                | 932 ms    | 3000 ms | met        |
| `interactive-history`                 | 1057 ms   | 3000 ms | met        |
| `interactive-home`                    | 928 ms    | 2500 ms | met        |
| `interactive-library`                 | 934 ms    | 3000 ms | met        |
| `interactive-mood`                    | 940 ms    | 3000 ms | met        |
| `interactive-soundscape`              | 985 ms    | 3000 ms | met        |
| `interactive-stats`                   | 934 ms    | 3000 ms | met        |
| `mixer-gain-change`                   | 32.5 ms   | 100 ms  | met        |
| `play-to-audio`                       | 62 ms     | 2000 ms | met        |
| `startup-to-healthy`                  | 188 ms    | 3000 ms | met        |
| `warm-astro-downloads`                | 0 count   | 0 count | met        |

Only the Home transfer size and the largest script miss their targets; the server sends static files uncompressed. Every other measure is already met by a wide margin and gets no change (spec 0013, FR-012).
