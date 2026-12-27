---
status: accepted
date: 2026-12-25
---

# 0001. Lists continue after a sort key sent in a request header

- **Context:** spec 0017 bounds every growing list (FR-001 to FR-005) across five modules. Name order is applied in Rust (Turkish rules; mix names are sealed), and keys can hold personal text (mix names, email addresses).
- **Decision:** a continuation is the hex-encoded sort key of the last returned item. The client sends it in the `List-Cursor` request header. Shared types live in `kernel`; name-ordered lists are read whole and sorted in the `infrastructure` crate, which returns where the key falls.
- **Alternatives:** offsets (skip or repeat items when the list changes); last id only (position lost on delete or rename); query parameter (keys end up in proxy logs); sort-key columns in SQL (migration, not needed at these sizes).
- **Consequences:** answers are bounded, reads are not (spec A8). Every new list uses the same header and shape. A proxy that drops unknown headers makes every batch the first one; the interface stops with an error when a batch brings nothing new, and the deployment document names the header.
