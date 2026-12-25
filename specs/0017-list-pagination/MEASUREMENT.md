# SC-001: measurement before any change (2026-12-25)

## Setup

Release build of `21446c1` (1.2.1 plus #227). Throw-away instance with made-up data: 173 programs in 16 categories, 1,067 meditations, 754 articles in 19 categories, 20 tags, a cover on every program and article. Sounds and mixes were not seeded or measured. Headless Chromium at 1440×900, server on the same machine (Ryzen 7 7800X3D). Each value is the median of 3 runs. Times vary by about 0.4 s between runs.

The made-up covers are stored at 768×1024 (43 KB, programs) and 1500×2000 (373 KB, articles). Real images change the byte counts.

## Server

Time the server spent per list request: Library programs 60–80 ms, articles 9–15 ms, admin Meditations programs 65 ms and library 105 ms, everything else under 7 ms.

## Showing the list (graphics card on)

| Screen | Shown | Shown, CPU 4× slower | Longest freeze, 4× | Slow frames while scrolling, 4× |
| --- | --- | --- | --- | --- |
| Library (173 cards) | 0.4 s | 1.0 s | 0.16 s | 0 % |
| Articles (754 cards) | 0.6 s | 1.9 s | 0.25 s | 20 % |
| Admin → Meditations | 0.8 s | 1.3 s | 0.40 s | 0 % |

Turning off the glass blur changed nothing measurable.

## Images

| Screen | Downloaded before any scroll | Everything loaded on 10 Mbit/s |
| --- | --- | --- |
| Library | 1.9 MB (45 covers, 99 more on scroll) | 2.8 s |
| Articles | 14.1 MB (42 covers) | 13.2 s |

Covers are sent with `Cache-Control: no-store`, so every visit downloads them again.

## What each fix would give (simulated in the browser, product code unchanged)

| Change | Articles, 10 Mbit/s | Articles shown, CPU 4× | Library, 10 Mbit/s |
| --- | --- | --- | --- |
| None | 13.2 s, 14.1 MB | 1.9 s | 2.8 s, 1.9 MB |
| Only 24 items | 4.0 s, 3.4 MB | 1.0 s | 1.5 s, 0.4 MB |
| Only card-sized images (384 px) | 1.3 s, 0.1 MB | 1.7 s | 1.2 s, 0.1 MB |
| Only skip drawing off-screen sections | not run | 1.2 s | no change |

The 4× values in this table come from the first run, without a graphics card. Its scroll frame numbers are not used here.

## Not reproduced

The stutter the owner reports on the Library did not show on this machine: no freeze at normal speed and smooth scrolling even at 4×. His device, browser, real images and network are not known.
