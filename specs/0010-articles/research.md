# Research — Spec 0010 Articles

Written during planning (`/ac:plan`), 2026-11-16. Approves with the plan, not the spec.

## R1 — Markdown editing surface for the admin editor

- **Decision:** CodeMirror 6 (`@codemirror/state`, `view`, `commands`, `language`, `lang-markdown`) wrapped in a Svelte 5 component, mounted with a dynamic `import()` inside `onMount`, plus a self-built toolbar and preview pane. No editor framework (ByteMD, Vditor, EasyMDE, Milkdown Crepe).
- **Rationale:** FR-006 requires a markdown editor whose toolbar can insert arbitrary markdown (including our media embeds) at the cursor and whose preview we control. CM6 is plain DOM — the only candidate with zero Svelte 5 risk — cursor insertion is one `view.dispatch`, and the preview is our own code so `media://` embeds render identically in preview and reading view (FR-012). Labels are our own bilingual catalog.
- **Alternatives considered:** ByteMD (Svelte 3/4 legacy syntax, stale ~21 months, unverified Svelte 5 compat), Vditor (23.6 MB unpacked, CDN-default assets, XSS history — poor fit for rendering admin content), EasyMDE (CM5 legacy, weaker a11y), Milkdown Crepe (WYSIWYG re-serializes markdown and may reformat `media://` embeds; heavier integration).
- **Sources:** researcher report 2026-11-16 (npm registry, GitHub APIs; cited in the plan run transcript), `src/apps/web-ui/package.json` (Svelte 5, no editor dep yet).

## R2 — Where markdown is rendered

- **Decision:** Client-side, in one shared renderer used by both the editor preview and the reading view: `marked` + DOMPurify, with a renderer override that turns `media://<id>` image tokens into `<img>`, `<audio controls>`, or `<video controls>` based on the media kind the article API reports. The server stores and returns raw markdown; it never produces HTML.
- **Rationale:** FR-012 (embeds at their body positions with standard controls) and FR-013 (script never executes) both need DOMPurify anyway on the client; one renderer removes preview/published drift. The repository's dependency allowlist for domain/application crates admits no markdown crate, so server rendering would strand comrak+ammonia in presentation — possible, but a second sanitizer stack for no user-visible gain. Media embeds also need the authenticated route URL, which the client already knows.
- **Alternatives considered:** comrak + ammonia server-side (duplicated sanitization stack, embed URL rewriting server-side, allowlist friction); rendering on upload and storing HTML (breaks editing, stores unsanitized-at-rest HTML).
- **Sources:** `scripts/check-boundaries.sh:34` (`LAYER_NEUTRAL_DEPS`), researcher report.

## R3 — Audio and video storage: transcode or pass-through

- **Decision:** Pass-through. Audio accepted after magic-byte sniffing as MP3, Ogg (Opus or Vorbis), WAV, or FLAC and stored byte-for-byte; video accepted as MP4 or WebM and stored byte-for-byte. No ffmpeg step in the articles module. Codec support is the browser's; the admin editor shows the accepted kinds.
- **Rationale:** Nothing in FR-007 requires transcoding, only content validation. Pass-through avoids an ffmpeg pipeline in a new module (the soundscape converter exists but modules cannot import each other, so it would be a copy). Admins authoring wellness articles control their sources; a later change can add transcoding without schema changes.
- **Alternatives considered:** copy the soundscape staged-ffmpeg pipeline (cost now, no requirement); reject non-Opus audio (hostile to admins with MP3 material).
- **Sources:** explorer report (soundscape `ffmpeg_opus_converter.rs` never shared across modules; no video code anywhere in `src/`).

## R4 — Media ownership and embed syntax

- **Decision:** Article media (cover + body) lives under the module root `media/articles/` with no user id, matching soundscape (`media/soundscape/`) and meditation. Bodies reference media with the image-token syntax `![](media://<media-id>)`; the audio/video distinction comes from the media kind stored at upload time, not from the syntax. Body images and covers are normalized through the existing web-api image normalizer (WebP, quality 88) with an `ImageSpec` of max 2048 px, 5 MiB output for body images and 1024 px, 5 MiB for covers, mirroring `CoverNormalizer`.
- **Rationale:** Articles are administrator-owned, like soundscape sounds and meditation programs, so no `user_deletion.rs` purge is needed (that adapter only wipes `media/identity/{user_id}`). One embed syntax keeps the editor, the parser, and the renderer trivially consistent; the kind is authoritative server-side, so the renderer cannot lie about what a blob is.
- **Alternatives considered:** per-user media folders (would need a deletion purge for admin-uploaded content — wrong ownership model); distinct `@[audio]`/`@[video]` syntaxes (two parsers, no gain); raw HTML `<audio>` tags in markdown (fights sanitization).
- **Sources:** explorer report (`media_store.rs` folder API, `user_deletion.rs:92-97` scope, `meditation.rs:445-467` CoverNormalizer).
