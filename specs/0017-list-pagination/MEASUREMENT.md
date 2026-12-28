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

The stutter the owner reports on the Library did not show on this machine: no freeze at normal speed and smooth scrolling even at 4×. His device, browser, real images and network were not known when this was measured. He named the device, browser and network later: see below.

## With card covers, before paging (2026-12-25)

Build of `39d382c` (released as 1.2.2), same data, script and headless Chromium as the first tables, median of 3 runs. Other work was running (load average about 11), so these times must not be compared with the first tables; bytes and image counts can be. The paged build is compared with this one.

| Screen | Shown | Shown, CPU 4× slower | Longest freeze, 4× | Slow frames while scrolling, 4× |
| --- | --- | --- | --- | --- |
| Library (173 cards) | 0.86 s | 1.10 s | 0.17 s | 0 % |
| Articles (754 cards) | 0.83 s | 2.02 s | 0.27 s | 19 % |
| Admin → Meditations | 0.85 s | 1.35 s | 0.44 s | 0 % |

| Screen, 10 Mbit/s | Downloaded before any scroll | Everything loaded |
| --- | --- | --- |
| Library | 0.2 MB (45 covers, 99 more on scroll) | 1.6 s |
| Articles | 0.2 MB (42 covers, 91 more on scroll) | 1.7 s |

Server time per list request in the same run: Library programs 84 ms, admin library 128 ms.

## Zen Browser (2026-12-25, after the owner's answer)

The owner sees the stutter on this machine, in Zen Browser (Firefox engine), on the Library, Articles and similar screens, over his home network.

### Setup

Installed Zen 1.27.1b with a new, empty profile, in a 2366×1424 window on a hidden virtual screen with the graphics card. The frame-rate limit was off, so a frame time is what the frame costs; one frame at 144 Hz lasts 6.9 ms. Same data as above, served from the same machine. Build with card covers (`39d382c`, released as 1.2.2) unless the row says otherwise. Median of 3 runs. "Only 24 cards" cuts the list answer to 24 items in the browser. Other work was running (load average 7.7).

"Freeze after click" is the longest stop after clicking the menu link on Home. "Freeze on load" is the longest stop when the page is opened by its address. "Slow frames" is the share of frames over 6.9 ms while scrolling.

### Library (173 cards, shown in 0.21 s)

| What was changed | Freeze after click | Freeze on load | Scroll frame: median / 95th / worst, ms | Slow frames |
| --- | --- | --- | --- | --- |
| Nothing | 64 ms | 70 ms | 3.3 / 5.2 / 6.5 | 0 % |
| Nothing, before card covers (`21446c1`) | 62 ms | 67 ms | 3.6 / 6.2 / 7.9 | 0.9 % |
| Only 24 cards | 17 ms | 40 ms | 2.7 / 4.4 / 5.7 | 0 % |
| No glass blur | 69 ms | 68 ms | 2.0 / 3.3 / 4.4 | 0 % |
| No shadows | 69 ms | 67 ms | 3.4 / 5.7 / 6.4 | 0 % |
| No view transition | 59 ms | 63 ms | 3.6 / 6.1 / 7.4 | 0.9 % |
| Skip drawing off-screen sections | 64 ms | 65 ms | 3.1 / 5.2 / 8.4 | 0.9 % |
| No images | 41 ms | 47 ms | 3.6 / 6.8 / 7.6 | 4.3 % |
| No animation | 57 ms | 54 ms | not comparable | not comparable |
| No background layer | 59 ms | 54 ms | not comparable | not comparable |

### Articles (754 cards, shown in 0.29 s)

| What was changed | Freeze after click | Freeze on load | Scroll frame: median / 95th / worst, ms | Slow frames |
| --- | --- | --- | --- | --- |
| Nothing | 157 ms | 145 ms | 3.7 / 14.2 / 36.4 | 17 % |
| Nothing, before card covers (`21446c1`) | 126 ms | 126 ms | 5.0 / 10.0 / 13.5 | 20 % |
| Only 24 cards | 40 ms | 60 ms | 2.8 / 5.6 / 10.8 | 0.7 % |
| No glass blur | 158 ms | 176 ms | 2.5 / 14.2 / 38.3 | 10 % |
| No shadows | 182 ms | 155 ms | 3.2 / 13.6 / 58.3 | 14 % |
| No view transition | 139 ms | 145 ms | 3.2 / 12.1 / 21.5 | 19 % |
| Skip drawing off-screen sections | 190 ms | 174 ms | 5.1 / 15.1 / 69.0 | 26 % |
| No images | 99 ms | 171 ms | 3.4 / 11.0 / 55.4 | 14 % |
| No animation | 204 ms | 102 ms | not comparable | not comparable |
| No background layer | 157 ms | 492 ms | not comparable | not comparable |

Without animation or without the background layer, the frame timer ran free while the page was at rest, so those scroll numbers cannot be compared with the other rows. The 492 ms is not explained.

Chromium in the same window, one run only: freeze on load 65 ms on the Library and 164 ms on Articles; scroll 3.1 / 6.3 / 8.4 ms and 1.7 / 15.8 / 17.4 ms. The Chromium part of the 3-run measurement failed and was not repeated.

### Result

- **No heavy stutter showed in Zen either.** Articles stops for about 0.15 s when it opens, and about 1 scroll frame in 6 is longer than a 144 Hz frame. The Library stops for about 0.07 s and scrolls without slow frames.
- **The number of cards in the page is the cause of what did show.** With 24 cards the Articles freeze after a click falls from 157 to 40 ms and its slow frames from 17 % to 0.7 %; the Library freeze falls from 64 to 17 ms.
- Glass blur makes a typical frame more expensive (3.3 to 2.0 ms and 3.7 to 2.5 ms without it), and without it Articles has 10 % slow frames instead of 17 %, but it does not change the freezes or the worst frames. Shadows, view transitions and skipping off-screen sections give no clear gain.
- **Card covers gave no gain in opening or scrolling with a local server.** Articles even measured a longer freeze and a longer worst frame with them (157 against 126 ms, 36 against 14 ms). The cause was not checked and may be noise from the other work. Their gain is in bytes over a network (first tables), which this run did not test.
- **No smaller fix than loading in batches was found.** Batches make opening light. Cards that were loaded stay on the page (spec A10), so scrolling far down brings their cost back.

### Differences from the owner's setup

Not measured: his Zen profile (extensions, Zen Mods, theme, settings), his real images, his server over the home network, frames locked to a 144 Hz screen (the virtual screen is not one, and that run was stopped), two monitors, and other programs running at the same time.

## Owner report on 1.2.2 (2026-12-27)

With 1.2.2, in his own Zen profile, the owner no longer sees the stutter. No numbers were taken; 1.2.2 has no paging.

## After paging, Library programs (PR 1, 2026-12-27)

### Setup

Release build of PR 1. Headless Chromium with the graphics card, 1440×900, server on the same machine, load average 3 to 6. Median of 5 runs, worst run in brackets. The list is scrolled with the mouse wheel to its end, then the first card row sideways. "Longest wait" is the longest gap between two frames. A batch is timed from its request to its cards being on the page.

The owner data set is the one used above (173 programs). The large data set is made up: 1,000 programs in 20 categories (200 in one), 3,000 meditations (300 in one program, 300 in none), 12 cover images repeated. It has no favorite programs.

This is another script than the tables above use, so their times must not be compared with these.

### Before and after, same script

The 1.2.2 build and the PR 1 build, same data and script, overview only (1.2.2 has no filtered views in the address). Median of 5 runs, worst run in brackets.

| Data, build | Shown | Cards before scroll | Longest wait opening | Longest task | Longest wait scrolling |
| --- | --- | --- | --- | --- | --- |
| Owner, 1.2.2 | 0.80 s | 173 | 50 ms (167) | 52 ms | 17 ms (583) |
| Owner, PR 1 | 0.33 s | 65 | 33 ms (175) | none over 50 ms | 17 ms (17) |
| Large, 1.2.2 | 0.81 s | 1,000 | 250 ms (598) | 166 ms | 17 ms (17) |
| Large, PR 1 | 0.33 s | 72 | 33 ms (359) | none over 50 ms | 17 ms (17) |

The 583 ms is one run of five and its cause was not checked.

### Result

| Data, view | Shown | Cards before scroll | Longest wait opening | Longest wait scrolling | Slowest further batch |
| --- | --- | --- | --- | --- | --- |
| Owner, overview | 0.33 s | 65 | 33 ms (175) | 17 ms (17) | 20 ms (24) |
| Owner, largest category (11) | 0.30 s | 11 | 26 ms (33) | 17 ms (17) | none needed |
| Owner, not started | 0.32 s | 65 | 17 ms (50) | 17 ms (17) | 19 ms (20) |
| Large, overview | 0.33 s | 72 | 33 ms (359) | 17 ms (17) | 31 ms (71) |
| Large, largest category (200) | 0.33 s | 50 | 33 ms (50) | 17 ms (17) | 57 ms (67) |
| Large, not started | 0.35 s | 72 | 33 ms (33) | 17 ms (17) | 27 ms (55) |

- **SC-002** (first programs within 1.5 s), **SC-003** (at most 80 cards before scroll) and **SC-013** (each batch within 1 s) are met for programs.
- **SC-004** (no wait over 200 ms, the longest wait of each run counts): 29 of 30, one outlier at browser start (359 ms, large data, overview). It is the first page a freshly started browser opens; the last measurement of this spec opens another page first and records that. A separate run of 10 browser starts shows the same without a list: a page without any list (`/about/`) opened first waits 191 to 342 ms, the Library opened first 142 to 275 ms, and the page opened second 17 to 33 ms. No task on the list pages took longer than 51 ms.
- Not measured: a slower processor, Zen Browser, real images, a network between browser and server.

## After paging, search, tags and favorites (PR 2, 2026-12-27)

Release build of PR 2, headless Chromium with the graphics card, 1440×900, large data set as above plus one tag on 400 meditations and 120 favorite meditations. Each view is scrolled with the mouse wheel to its end. A batch is timed from its request to its cards being on the page. Median of 5 runs, worst run in brackets.

| View | Matches | Shown | Cards before scroll | Slowest further batch |
| --- | --- | --- | --- | --- |
| Search (`meditation 1`) | 2,356 | 0.81 s (0.86) | 50 | 237 ms (384) |
| Tag filter | 400 | 0.80 s (0.81) | 50 | 78 ms (131) |
| Favorites | 120 | 0.80 s (0.82) | 50 | 32 ms (66) |

- **SC-013** (each batch within 1 s) is met for the Library search, the tag filter and the favorites.
- Not measured: the article search (PR 5), a progress state on this run (measured with PR 1), a slower processor, Zen Browser.
