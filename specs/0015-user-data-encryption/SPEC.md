---
title: User data encryption at rest
id: 0015-user-data-encryption
status: draft
capability: privacy
created: 2026-12-06
plan:
supersedes:
---

# Spec 0015: User data encryption at rest

## Intent

Members write private text into MediOSS: mood notes, notes on meditations and the names of their mixes. They also upload a profile picture. Today all of this is stored in plain form. Anyone who gets a copy of the database file, a backup or the media folder can read it. The PRD promises that admins never see another user's content, mood data or journal entries (Success Metrics, "Instance Insight"), and it lists "Diary encryption at rest" as an open question. This change answers that question: each user's personal content is stored encrypted under a key that belongs to that user alone, and the user keys are protected by a server key that the operator keeps outside the data. Members see no change in how the app works.

## Threat model

The change must hold against these four cases. Each requirement below traces to at least one of them.

- **T1, stolen copy.** A person gets the database file, its journal files or the media folder. They do not have the server key. They must not read any protected content.
- **T2, cross-user read.** A signed-in member reads data through a defect in an ownership check, or a record's owner link is changed in storage. They must not read another user's protected content.
- **T3, curious admin.** An admin uses the app, or reads the database or a backup directly, without the server key. They must not read another user's protected content.
- **T4, backup copy.** A copy of the data directory, made by any method, stays unreadable without the server key.

Not in the threat model: a person who holds both the server key and the data, or who controls the running server process. See Assumptions (A1) and Out of Scope.

## Terminology

- **Protected content**: the per-user values that this change stores only in encrypted form. They are:
  - the note of a mood entry;
  - the text of a practice note (a member's note on a meditation);
  - the name of a soundscape mix;
  - the member's profile picture file;
  - any per-user free-text field or per-user uploaded file that a later change adds.
- **Unprotected data**: every other stored value. See "What stays unencrypted" below for the list and the reason for each.
- **User data key**: a key that belongs to one user and protects only that user's protected content.
- **Server key**: one secret per instance. The operator supplies it through configuration or the environment. It protects every user data key. It is never stored in the data directory.
- **Plain form**: protected content stored so that a reader of the file can read it without a key.
- **Conversion**: the one-time change of protected content from plain form to encrypted form on an instance that already has data.
- **Key rotation**: replacing the server key with a new one, so that the old key no longer opens the instance.
- **Data directory**: `$MEDIOSS_DATA_DIR`, which holds the database file, its journal files and the media folder (docs/DEPLOYMENT.md, Backup Strategy).
- **Marker**: a unique test string written into protected content, so that a byte search can show whether it appears in plain form anywhere.

## User Stories

### US1: My private writing is unreadable in a stolen copy (Priority: P1)

As a member, I want my notes, mix names and profile picture to be unreadable to anyone who gets a copy of the server's data, so that I can write honestly.

Priority reason: this is the core promise (T1, T3, T4). Without it, the other stories add nothing.

**Independent test:** write markers into every kind of protected content, copy the data directory, and search every byte of the copy for the markers.

- **Given** a member saved a mood note, a practice note, a mix name and a profile picture, each with a marker, **when** the data directory is copied, **then** no marker appears in any file of the copy (FR-001).
- **Given** the same data, **when** the member opens Mood, the timeline, a meditation's notes, the mixer and their profile, **then** each shows exactly what they saved (FR-004).
- **Given** a copy of the data directory and no server key, **when** a person opens the database with any tool, **then** they see protected content only as unreadable bytes (FR-001, FR-006).

### US2: My data stays mine even when a check fails (Priority: P1)

As a member, I want my protected content to open only under my own key, so that a defect in an ownership check cannot show my notes to another member.

Priority reason: ownership checks exist today, but one defect would expose every note (T2). A second, independent barrier is part of the core promise.

**Independent test:** change the owner link of one member's mood entry to a second member in storage, then request the entry as the second member.

- **Given** member A's mood entry with a marker note, **when** its owner link in storage is changed to member B and B requests it, **then** B gets a "not found" answer and the marker appears in no response (FR-003).
- **Given** A's encrypted note copied into one of B's records, **when** B opens that record, **then** the note does not open and B sees the unreadable placeholder (FR-003, FR-005).

### US3: My existing data is protected on upgrade, and nothing is lost (Priority: P1)

As a member on an instance that already holds my notes, I want the upgrade to protect them without losing any, so that my history is safe and complete.

Priority reason: without conversion, every existing instance keeps its plain notes, and the promise is false for current members.

**Independent test:** take a copy of an instance with plain notes, start the new version on it, compare every item before and after, and search for markers.

- **Given** an instance with plain protected content, **when** the new version starts, **then** every item is converted before the first request is served, and every item reads back the same (FR-009).
- **Given** a conversion that is stopped part way, **when** the server starts again, **then** the conversion continues and ends with no item lost or duplicated (FR-009).
- **Given** a finished conversion, **when** the data directory is searched for markers, including deleted space in the database file, **then** none is found (FR-009).

### US4: Account changes keep my data, and deleting my account destroys it (Priority: P2)

As a member, I want a password reset to keep my notes, my export to stay a readable file, and my account deletion to make my data unrecoverable.

Priority reason: these flows exist today (specs 0001, 0004, 0008) and must keep working. Each one touches the user data key.

**Independent test:** reset a member's password through the admin screen and through the operator command, export, delete the account, and check each result.

- **Given** a member with notes, **when** the admin or the operator command resets the password, **then** the member signs in with the new password and reads every note (FR-010).
- **Given** a member with notes, **when** they export, **then** the file holds their notes as readable text, as in spec 0008, and opens without any key (FR-012).
- **Given** an export file, **when** a member imports it on an instance with a different server key, **then** every note is restored and duplicate detection works as in spec 0008 (FR-013).
- **Given** a deleted member, **when** a copy of one of their encrypted items is put back into storage, **then** nothing can open it, even with the server key (FR-011).

### US5: The operator cannot start the server in an unsafe state (Priority: P1)

As an operator, I want the server to refuse to start when the server key is missing or wrong, so that it never writes plain notes and never makes notes unreadable by mistake.

Priority reason: a silent fallback to plain storage, or a start with the wrong key, would break the promise without anyone seeing it.

**Independent test:** start the server with no key, a short key, a key file inside the data directory and a wrong key, and check each refusal.

- **Given** no server key, **when** the server starts, **then** it stops with a message that names the missing setting, and the data directory is not changed (FR-007).
- **Given** a key that is not the one that protects the existing user data keys, **when** the server starts, **then** it stops with a message that says the key does not match, and the key value appears nowhere in the output (FR-007).

### US6: The operator can replace the server key (Priority: P3)

As an operator, I want to replace the server key without data loss, so that I can respond when the key may have leaked.

Priority reason: it is needed after a suspected leak, which is rare. The other stories deliver value without it.

**Independent test:** rotate the key on a copy of an instance, then start with the old key and with the new key.

- **Given** an instance and a new server key, **when** the operator runs the rotation, **then** the server starts with the new key, refuses the old key, and every member reads every note (FR-008).
- **Given** a rotation that is stopped part way, **when** the operator runs it again, **then** it completes and no user data key is lost (FR-008).

## Functional Requirements

### ADDED

- **FR-001** (US1; T1, T3, T4) THE SYSTEM SHALL store protected content only in encrypted form: in the database, in its journal files, in the media folder, and in any temporary file that remains after the request that wrote it ends.
- **FR-002** (US2; T2) THE SYSTEM SHALL encrypt each user's protected content with that user's own user data key, and SHALL never use one user data key for two users.
- **FR-003** (US2; T2) IF protected content is read in the context of a user who is not its owner (including a record whose owner link was changed in storage, or an encrypted value copied into another user's record) THEN THE SYSTEM SHALL not reveal it: a request for that item answers 404, as for a missing item today, and a value that appears inside the reading user's own record shows the placeholder of FR-005.
- **FR-004** (US1) WHEN the owner reads their own protected content THE SYSTEM SHALL return exactly the value they saved (the same characters, or the same file bytes) on every screen and response that shows it today.
- **FR-005** (US2) IF an item of protected content cannot be decrypted for its owner THEN THE SYSTEM SHALL still return the rest of the list or page, show a fixed placeholder in place of that value ("This note cannot be read." for a note, "This name cannot be read." for a mix name, both in English and Turkish; the default picture for a profile picture), let the owner delete or replace the item, and log the item's identity without its content.
- **FR-006** (US1, US5; T1, T4) THE SYSTEM SHALL protect every user data key with the server key, and SHALL never write the server key or an unprotected user data key to the database, the data directory, a log, an error message or a response.
- **FR-007** (US5) IF at startup the server key is missing, holds less than 32 bytes of key material, is read from a file inside the data directory, or does not match the key that protects the existing user data keys THEN THE SYSTEM SHALL refuse to start, print a message that names the problem and the setting (never the value), and change nothing in the data directory.
- **FR-008** (US6) WHEN the operator runs the key rotation with the current and a new server key THE SYSTEM SHALL protect every user data key with the new key without changing any protected content, SHALL refuse the old key after the rotation completes, and SHALL resume an interrupted rotation without loss of any user data key.
- **FR-009** (US3) WHEN the server starts, or the operator runs the conversion on a data directory without starting the server, and protected content exists in plain form THE SYSTEM SHALL convert it before it serves any request. A second run SHALL change nothing, a run after an interruption SHALL continue where the last one stopped, the conversion SHALL lose and duplicate no item, and SHALL leave no plain copy anywhere in the data directory, including deleted space in the database file and its journal files.
- **FR-010** (US4) WHEN a user's password is changed by the user, reset by the admin, or reset with the `reset-password` operator command THE SYSTEM SHALL keep all of that user's protected content readable to that user.
- **FR-011** (US4; T4) WHEN a user is deleted THE SYSTEM SHALL destroy that user's data key as part of the deletion, so that no protected item of that user that remains anywhere in the data directory can be decrypted, even with the server key.
- **FR-012** (US4) WHEN a user exports their data THE SYSTEM SHALL produce the same file as spec 0008, with protected content as readable text that opens without any key, and with only the requesting user's data.
- **FR-013** (US4) WHEN a user imports an export file THE SYSTEM SHALL store the imported protected content under the importing user's data key, and SHALL apply the duplicate detection of spec 0008 (FR-007 there) to the readable values.
- **FR-014** (US1; T1) THE SYSTEM SHALL compute statistics, trends, timeline order, filters and sort order only from unprotected data, and SHALL offer no server-side search over protected content.
- **FR-015** (US1; T1, T3) THE SYSTEM SHALL never write protected content in readable form to a log or an error message, at any log level.
- **FR-016** (US3) THE SYSTEM SHALL remove the plain form of an item only after it has read back the encrypted form and found it equal to the original. WHEN the operator runs the reverse conversion with the server key THE SYSTEM SHALL return every protected item to plain form, so that an upgrade can be undone without a backup.

### PRESERVED

- **PB-1** Sign-in with email and password, the login throttle, the first-run setup check and the admin's user management (list, create, disable, reset password) work as they do today.
- **PB-2** Mood statistics, trend charts, the unified timeline and practice statistics show the same numbers for the same data.
- **PB-3** The export and import formats, the CSV columns and the duplicate detection of spec 0008 do not change. Mixes stay out of the export, as today.
- **PB-4** A request for another user's item answers 404, not 403, as today.
- **PB-5** No route shows an admin another user's mood data, notes, mix names or profile picture (PRD, Instance Insight; spec 0008 PRESERVED).
- **PB-6** User deletion stays idempotent: a deletion that stops part way completes when it runs again.
- **PB-7** A backup made by copying the data directory, as in docs/DEPLOYMENT.md, stays a complete backup. Restoring it needs the same server key.
- **PB-8** The performance targets of spec 0013 and the existing end-to-end and accessibility suites still pass.

## What stays unencrypted

Each item below stays in unprotected form. The reason is stated so that a later change can revisit it.

- **Email (sign-in identifier).** Sign-in must find the account before any key is known, and the email must stay unique.
- **Password hash.** It is already a one-way value.
- **Role, account flags, display name.** The admin's user management shows them (spec 0004). The display name labels the account in the same way as the email. See Assumption A4.
- **Mood score, timestamps and record identifiers.** Statistics, trends, the timeline and sort order need them (FR-014).
- **Practice records**: completions, playback positions and favorites. They hold only a meditation reference, a position and times. Statistics, "continue" and "recent programs" need them.
- **Mix contents**: which sounds a mix uses and at which volume. They are not free text.
- **The shared library**: meditations, programs, categories, tags, articles, built-in and uploaded sounds. They belong to the instance, not to a user.
- **Login attempts and sessions.** They hold no protected content, and the throttle must work before sign-in.

## User Experience

No screen, flow or control changes. Members and admins use the app as today.

One new visible state exists: the unreadable placeholder (FR-005). It replaces one value inside an existing list or page. It is plain text in English and Turkish, read by screen readers like the text it replaces, and needs no new control. The owner can delete or replace the item with the existing controls. Every other state (success, empty, loading, error, unauthorized) is unchanged and covered by PB-1 to PB-8.

Operators see new startup messages (FR-007) and a conversion report (FR-009) in the server output.

## Key Entities

- **Server key**: one per instance. Supplied by the operator from outside the data directory. Protects every user data key. Replaced only by key rotation.
- **User data key**: one per user. Created before the user's first protected item is stored. Stored only in protected form. Destroyed when the user is deleted.
- **Protected item**: one value of protected content. It belongs to exactly one user and opens only with that user's data key.
- **Key check**: a stored value that lets startup confirm that the supplied server key is the right one, without revealing the key.
- **Conversion progress**: the state that lets an interrupted conversion or rotation resume.

## Success Criteria

- **SC-001** (FR-001, FR-006, FR-015) Two members save markers in every kind of protected content, with the log at its most verbose level. A byte search of a copy of the data directory (database, journal files, media) and of the full server log finds 0 markers and 0 bytes of the server key. The search runs once on a running server and once after it stops.
- **SC-002** (FR-004) For 100% of seeded items, including notes with emoji, Turkish characters, newlines and the longest length the app accepts, each screen shows the exact saved value, and each profile picture is returned byte for byte.
- **SC-003** (FR-002, FR-003) For each kind of protected content, moving a record's owner link to a second member, and copying an encrypted value into a second member's record, gives that member a 404 or the placeholder in 100% of cases, and the marker in 0 responses.
- **SC-004** (FR-007) Each of the four bad-key cases (missing, short, file inside the data directory, wrong key) stops the server within 3 seconds with a message that names the problem. The key value appears in 0 output lines. A checksum of every file in the data directory is the same before and after.
- **SC-005** (FR-009) On a copy of the spec 0013 reference data set, where every mood entry has a note and the member has a note on each of the 50 meditations, the conversion completes within 60 seconds on the reference machine. The item count and every value are the same before and after, and a marker search finds 0 markers. A second run changes nothing. A run killed at three different points and restarted ends with the same result.
- **SC-006** (FR-010) After a self-service password change, an admin reset and an operator command reset, 100% of the member's protected content is readable.
- **SC-007** (FR-011) After a member is deleted, an encrypted item of that member saved before the deletion and put back into storage cannot be opened by the server with the server key (0 of all such items open).
- **SC-008** (FR-012, FR-013) The export and import round trip of spec 0008 (its SC-001) gives the same result on an encrypted instance, also when the target instance has a different server key. The export file contains the notes as readable text.
- **SC-009** (FR-014; PB-8) On the reference data set of SC-005, every spec 0013 target is still met: first content of Mood within 1 second, and the server answers the Mood list, Mood statistics and the timeline within their 0013 targets at the 95th percentile. A Mood list of 100 notes takes at most 5 ms more server time than the same list before this change. An already converted instance starts and answers its health check within 3 seconds.
- **SC-010** (FR-008) After a rotation, the server starts with the new key and refuses the old key, and 100% of protected content is readable. A rotation killed part way and run again completes with 0 lost user data keys.
- **SC-011** (FR-005) With one corrupted item in a list of 100, the list shows 99 values and 1 placeholder, the owner deletes the corrupted item, and the accessibility scan passes in English and Turkish.
- **SC-013** (FR-016) On a copy of the reference data set, a conversion followed by the reverse conversion gives, for 100% of items, the same value as before. A conversion in which one write is made to fail leaves the plain form of that item in place and no item lost.
- **SC-012** (PB-1 to PB-8) The existing unit, route, end-to-end and accessibility suites pass without changes to their expectations.

## Edge Cases

- **Empty values.** A mood entry without a note stays without a note. An empty value is not encrypted into a non-empty value. The fact that a note exists, and its approximate length, stay visible (Assumption A6).
- **Fresh instance.** With no users, any valid server key is accepted and becomes the instance key. The first user's data key is made before the first protected item is stored.
- **Lost server key.** All protected content is permanently unreadable. Startup refuses (FR-007). There is no recovery path. Operator documentation says this in plain words.
- **Backup restored to a new host.** It works only with the same server key. With a different key, startup refuses (FR-007).
- **Backups taken before conversion.** They still hold plain content. The system cannot change them. Operator documentation tells the operator to destroy or protect them.
- **Downgrade.** An older version cannot read converted content. Rollback is the reverse conversion (FR-016) before the older version starts, or a restore of a backup taken before the upgrade, as for every migration today (docs/DEPLOYMENT.md).
- **Concurrent first writes.** Two requests from a new user at the same moment create exactly one user data key.
- **Account created or deleted during conversion.** Not possible: the server serves no request until the conversion ends (FR-009).
- **Deletion stops part way.** If the key is destroyed and some rows remain, those rows can no longer be read. The next run of the deletion removes them (PB-6).
- **Rotation stops part way.** Every user data key stays readable with the old key or the new key, and a second run completes the rotation (FR-008).
- **Corrupted or tampered value.** The placeholder is shown (FR-005). Changed bytes never give a different readable value.
- **Temporary files.** A profile picture is processed before it is stored. No readable copy of it remains in the data directory after the request ends (FR-001). The temporary folder is still emptied at startup.
- **Import duplicates.** Duplicate detection compares readable values, so an import of the same file twice adds nothing (FR-013).
- **Server key in a process listing or log.** The key is never printed (FR-006, FR-007). Operator documentation recommends an environment variable or a secret file over a command-line argument.

## Assumptions

- **A1. Decision (owner may overturn): user data keys are protected by the server key, not derived from the user's password.** A password reset, an admin reset or the `reset-password` operator command keeps the user's data (FR-010). Trade-off: an operator who has both the server key and the data can read every user's protected content. Keys derived from the password would stop that, but a forgotten password would then mean the permanent loss of all of that user's notes, and an admin reset would erase them. A self-hosted wellness app for a household or a small group favours recovery.
- **A9. Decision (owner may overturn): the upgrade is reversible without a backup.** The conversion keeps each plain item until its encrypted form is verified, and an operator command converts back to plain form. Backups taken before the upgrade still hold plain content (see Edge Cases).
- **A2.** The server key is a new, separate setting. It is not `SESSION_SECRET`, which stays only the first-run setup check. The setup script and the operator documentation tell the operator how to make and keep it.
- **A3.** The conversion runs at startup by default, so an upgrade needs no extra step. The same conversion can also run as an operator command on a data directory without starting the server, so an operator can test it on a copy first.
- **A4.** The display name stays unencrypted, because the admin's user management shows it and it labels the account like the email. A member who wants privacy can leave it empty. (See the question returned with this draft.)
- **A5.** Members' mix names are protected content, because they are free text a member types. Mixes are still not exported (PB-3).
- **A6.** Encrypted values may reveal whether a value exists and its approximate length. Padding values to hide length is not required.
- **A7.** The placeholder text of FR-005 is new copy in English and Turkish. It is the only text this change adds to the UI.
- **A8.** Statistics already use only scores and timestamps. No current feature searches note text on the server, so FR-014 removes no feature.

## Out of Scope

- Keys derived from the user's password, end-to-end encryption, and protection against an operator who holds both the server key and the data (A1).
- Protection against an attacker who controls the running server process or its memory.
- Encryption of the whole database file. Host disk encryption stays the recommendation in addition to this change.
- Encryption of the items listed under "What stays unencrypted".
- Rotation of one user's data key on demand.
- Recovery or escrow of a lost server key.
- An external key service or a hardware key store.
- Changing or purging backups made before the conversion.
- Server-side search of note text.
- **Split:** proposed `0015-user-data-encryption` (FR-001 to FR-007, FR-009 to FR-016) and `0016-server-key-rotation` (FR-008). Kept as one by default: rotation is one requirement and must be designed together with how user data keys are protected. The owner may split it.

## Clarifications

_None yet._

## Deviations

_None yet._
