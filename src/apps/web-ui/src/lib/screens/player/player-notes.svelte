<!--
  @component
  Meditation notes (FR-046, FR-047): feed items newest first with their
  local date and time, a pill input whose Add is unavailable while blank,
  and delete through the shared ConfirmDialog (Cancel keeps the note).
  Loads on its own, so a playback failure never blocks it (FR-048).
-->
<script lang="ts">
  import { untrack } from "svelte";
  import {
    createNote,
    deleteNote,
    notesUrl,
    type Note,
  } from "$lib/api/meditation";
  import { type ServerReason } from "$lib/api/server-reason";
  import { failureMessage, reasonOf } from "$lib/api/failure";
  import LoadMore from "$lib/components/content/load-more.svelte";
  import FeedItem from "$lib/components/content/feed-item.svelte";
  import ConfirmDialog from "$lib/components/dialogs/confirm-dialog.svelte";
  import { announce } from "$lib/components/feedback/announcer.svelte";
  import InlineMessage from "$lib/components/feedback/inline-message.svelte";
  import RegionState from "$lib/components/feedback/region-state.svelte";
  import AppIcon from "$lib/components/icons/app-icon.svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import { Panel } from "$lib/components/ui/panel/index.js";
  import { Textarea } from "$lib/components/ui/textarea/index.js";
  import { formatDateTime } from "$lib/i18n/formatting/date-time-format";
  import { unreadableMessages } from "$lib/i18n/common.messages";
  import { locale, t } from "$lib/i18n/locale.svelte";
  import { PagedList } from "$lib/list/paged-list.svelte";
  import { formatUnreadableDisplay } from "$lib/unreadable";
  import { playerMessages as m } from "./player.messages";

  type Props = { meditationId: number; refresh?: number };

  let { meditationId, refresh = 0 }: Props = $props();

  const notes = new PagedList<Note>({ action: "notes.load" });
  let draft = $state("");
  let adding = $state(false);
  let addFailure = $state<ServerReason | null>(null);
  let pendingDelete = $state<Note | null>(null);
  let confirmOpen = $state(false);
  let input = $state<HTMLTextAreaElement | null>(null);

  const reasonText = (reason: ServerReason, fallback: typeof m.noteAddFailed) =>
    t(failureMessage(reason, fallback).message);

  $effect(() => {
    const url = notesUrl(meditationId);
    untrack(() => void notes.start(url));
  });
  // The completion dialog tried to save one.
  $effect(() => {
    if (refresh > 0) untrack(() => void notes.reload(1));
  });

  async function addNote(event: SubmitEvent) {
    event.preventDefault();
    const written = draft;
    const text = written.trim();
    if (!text || adding) return;
    adding = true;
    addFailure = null;
    try {
      await createNote(meditationId, text);
      // What was typed since the click is the next note and stays.
      if (draft === written) draft = "";
      await notes.reload(1);
      announce(t(m.noteAdded));
    } catch (error) {
      addFailure = reasonOf(error);
    } finally {
      adding = false;
    }
  }

  function askDelete(note: Note) {
    pendingDelete = note;
    confirmOpen = true;
  }

  async function runDelete() {
    const note = pendingDelete;
    if (!note) return;
    await deleteNote(meditationId, note.id);
    await notes.reload();
    announce(t(m.noteDeleted));
  }
</script>

<Panel aria-labelledby="player-notes-heading">
  {#snippet heading()}
    <h2 id="player-notes-heading" class="text-heading text-ink-strong">
      {t(m.notesHeading)}
    </h2>
    <p class="mt-1 text-sm text-ink-body">{t(m.notesHint)}</p>
  {/snippet}

  <form class="mb-4 flex flex-col gap-3" onsubmit={addNote}>
    <label for="player-note" class="text-sm font-medium text-ink-body">
      {t(m.noteLabel)}
    </label>
    <Textarea
      id="player-note"
      bind:ref={input}
      bind:value={draft}
      placeholder={t(m.notePlaceholder)}
    />
    {#if addFailure}
      <InlineMessage tone="error" role="alert">
        {reasonText(addFailure, m.noteAddFailed)}
      </InlineMessage>
    {/if}
    <Button
      type="submit"
      variant="primary"
      class="self-start"
      busy={adding}
      disabled={!draft.trim()}
    >
      {t(m.addNote)}
    </Button>
  </form>

  <RegionState
    status={notes.status}
    minHeight="8rem"
    errorMessage={notes.failure
      ? reasonText(notes.failure, m.notesLoadFailed)
      : undefined}
    onRetry={() => void notes.loadMore()}
    emptyTitle={t(m.notesEmptyTitle)}
    emptyText={t(m.notesEmptyText)}
  >
    <ul class="flex flex-col">
      {#each notes.items as note (note.id)}
        <FeedItem
          as="li"
          source={t(m.noteSource)}
          body={formatUnreadableDisplay(note.text, t(unreadableMessages.note))}
          meta={formatDateTime(note.created_at, locale.current)}
          align="end"
        >
          {#snippet actions()}
            <Button variant="ghost" size="sm" onclick={() => askDelete(note)}>
              <AppIcon name="trash" size={18} />
              {t(m.deleteNote)}
            </Button>
          {/snippet}
        </FeedItem>
      {/each}
    </ul>
    <div class="mt-4">
      <LoadMore list={notes} name={t(m.notesHeading)} automatic />
    </div>
  </RegionState>
</Panel>

<ConfirmDialog
  bind:open={confirmOpen}
  title={t(m.deleteNoteTitle)}
  itemName={pendingDelete?.text}
  consequence={t(m.deleteNoteConsequence)}
  confirmLabel={t(m.deleteNote)}
  destructive
  onConfirm={runDelete}
  fallbackFocus={() => input}
/>
