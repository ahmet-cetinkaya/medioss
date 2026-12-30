<!--
  @component
  Opens when the meditation ends and its completion records (PB-3): a warm
  congratulations dialog, nothing required. The field opens empty, and text
  left in it when the dialog closes (Continue, X, Escape, or an outside
  click) becomes a new note, so earlier thoughts stay as they were. A note
  being saved holds the dialog until the result; one that cannot be saved
  keeps it open once, with the text, and the next close leaves anyway.
  Continue then navigates back to the program (or Library when the meditation
  is in no program).
-->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { createNote } from "$lib/api/meditation";
  import { announce } from "$lib/components/feedback/announcer.svelte";
  import InlineMessage from "$lib/components/feedback/inline-message.svelte";
  import GeneratedArtwork from "$lib/components/content/generated-artwork.svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import * as Dialog from "$lib/components/ui/dialog/index.js";
  import { Textarea } from "$lib/components/ui/textarea/index.js";
  import { t } from "$lib/i18n/translate";
  import { ROUTES } from "$lib/navigation/routes";
  import { createCompletionNote } from "./completion-note";
  import { playerMessages as m } from "./player.messages";

  // Closing waits for the save, so a server that never answers must not hold it.
  const SAVE_TIMEOUT_MS = 10_000;

  type Props = {
    open?: boolean;
    meditationId: number;
    /** null when the meditation is in no program; undefined while looking up. */
    programId: number | null | undefined;
    /** After every attempt: one that got no answer may still have been stored. */
    onSaveSettled: () => void;
  };

  let {
    open = $bindable(false),
    meditationId,
    programId,
    onSaveSettled,
  }: Props = $props();

  let draft = $state("");
  let saving = $state(false);
  let saveFailed = $state(false);
  let continueButton = $state<HTMLElement | null>(null);

  // A busy button is disabled, which drops the keyboard focus out of the dialog.
  async function restoreFocus() {
    await tick();
    if (document.activeElement === document.body) continueButton?.focus();
  }

  const note = createCompletionNote({
    send: async (text) => {
      announce(t(m.doneSaving));
      try {
        await createNote(
          meditationId,
          text,
          AbortSignal.timeout(SAVE_TIMEOUT_MS),
        );
        announce(t(m.doneSaved));
      } finally {
        onSaveSettled();
      }
    },
    onChange: (state) => {
      saving = state.saving;
      saveFailed = state.failed;
      if (state.failed) void restoreFocus();
    },
  });

  $effect(() => {
    if (!open) return;
    draft = "";
    untrack(note.reset);
  });

  // X, Escape and outside clicks.
  async function dismiss() {
    if (await note.dismiss(draft)) open = false;
  }

  // Continue saves first, so navigation cannot cancel the request.
  async function continueToProgram() {
    if (!(await note.save(draft))) return;
    open = false;
    location.assign(
      programId
        ? `${ROUTES.program.path}?id=${programId}`
        : ROUTES.library.path,
    );
  }
</script>

<Dialog.Root
  bind:open={() => open, (next) => (next ? (open = true) : void dismiss())}
>
  <Dialog.Content class="motion-safe:data-[state=open]:duration-1500">
    <div
      class="grid gap-5 motion-safe:animate-in motion-safe:duration-1500 motion-safe:delay-500 motion-safe:fade-in-0 motion-safe:slide-in-from-bottom-4 motion-safe:fill-mode-both"
    >
      <div class="flex flex-col items-center gap-2 text-center">
        <span
          aria-hidden="true"
          class="relative block size-24 overflow-hidden rounded-tile motion-safe:animate-breathe"
        >
          <GeneratedArtwork seed={meditationId} category="meditation" wash />
        </span>
        <Dialog.Title class="text-greeting text-ink-strong">
          {t(m.doneTitle)}
        </Dialog.Title>
        <Dialog.Description>{t(m.doneText)}</Dialog.Description>
      </div>

      <label for="player-done-note" class="text-sm font-medium text-ink-body">
        {t(m.doneNoteLabel)}
      </label>
      <Textarea
        id="player-done-note"
        bind:value={draft}
        placeholder={t(m.notePlaceholder)}
        readonly={saving}
        aria-describedby="player-done-note-hint"
      />
      <p id="player-done-note-hint" class="-mt-3 text-sm text-ink-muted">
        {t(m.doneNoteHint)}
      </p>
      {#if saveFailed}
        <InlineMessage tone="error" role="alert">
          {t(m.doneNoteNotSaved)}
        </InlineMessage>
      {/if}

      <Dialog.Footer>
        <Button
          bind:ref={continueButton}
          busy={saving}
          onclick={() => void continueToProgram()}
        >
          {t(programId ? m.doneContinue : m.doneContinueLibrary)}
        </Button>
      </Dialog.Footer>
    </div>
  </Dialog.Content>
</Dialog.Root>
