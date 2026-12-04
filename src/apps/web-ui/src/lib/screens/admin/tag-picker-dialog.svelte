<!-- @component Dialog to manage a meditation's tags (checkboxes in a fieldset, at most 10). -->
<script lang="ts">
  import {
    setMeditationTags,
    type AdminTag,
    type Meditation,
  } from "$lib/api/meditation";
  import * as Dialog from "$lib/components/ui/dialog/index.js";
  import { Button } from "$lib/components/ui/button/index.js";
  import InlineMessage from "$lib/components/feedback/inline-message.svelte";
  import { actionMessages } from "$lib/i18n/common.messages";
  import { t } from "$lib/i18n/locale.svelte";
  import { meditationAdminMessages as m } from "./admin.messages";
  import { describeFailure } from "$lib/components/dialogs/form-dialog.svelte";
  import { say } from "./meditations-say";

  let {
    id,
    allTags,
    onChanged,
  }: {
    id: string;
    allTags: AdminTag[];
    onChanged: () => Promise<void>;
  } = $props();

  let open = $state(false);
  let target = $state<Meditation | null>(null);
  let selectedIds = $state<Set<number>>(new Set());
  let busy = $state(false);
  let failure = $state<ReturnType<typeof describeFailure> | null>(null);

  export function ask(meditation: Meditation) {
    target = meditation;
    selectedIds = new Set(meditation.tags?.map((t) => t.id) ?? []);
    failure = null;
    open = true;
  }

  const selectedCount = $derived(selectedIds.size);
  const atLimit = $derived(selectedCount >= 10);

  function toggleTag(tagId: number) {
    const next = new Set(selectedIds);
    if (next.has(tagId)) {
      next.delete(tagId);
    } else {
      if (next.size >= 10) return;
      next.add(tagId);
    }
    selectedIds = next;
  }

  async function runSave() {
    if (!target || busy) return;
    busy = true;
    failure = null;
    try {
      await setMeditationTags(target.id, Array.from(selectedIds));
      say(m.tagsUpdated, { name: target.name });
      open = false;
      await onChanged();
    } catch (error) {
      failure = describeFailure(error);
    } finally {
      busy = false;
    }
  }
</script>

<Dialog.Root bind:open>
  <Dialog.Content
    showCloseButton={false}
    escapeKeydownBehavior={busy ? "ignore" : "close"}
    interactOutsideBehavior={busy ? "ignore" : "close"}
    aria-busy={busy}
  >
    <form
      class="grid gap-5"
      onsubmit={(e) => {
        e.preventDefault();
        void runSave();
      }}
    >
      <Dialog.Header>
        <Dialog.Title>{t(m.tagPickerTitle)}</Dialog.Title>
        <Dialog.Description>{target?.name}</Dialog.Description>
      </Dialog.Header>

      <div class="grid gap-3">
        {#if target?.tags && target.tags.length > 0}
          <div class="text-sm text-ink-muted">
            <span class="font-medium text-ink-strong">{t(m.currentTags)}:</span>
            {target.tags.map((t) => t.name).join(", ")}
          </div>
        {/if}

        {#if allTags.length > 0}
          <fieldset
            class="grid max-h-60 grid-cols-1 gap-2 overflow-y-auto pe-1"
          >
            <legend class="sr-only">{t(m.tagPickerTitle)}</legend>
            {#each allTags as tag (tag.id)}
              {@const checked = selectedIds.has(tag.id)}
              {@const disabled = !checked && atLimit}
              <label
                class="flex items-center gap-3 rounded-tile border border-rim bg-surface-solid/50 p-3 text-start hover:bg-surface-solid/80 cursor-pointer {disabled
                  ? 'opacity-60 cursor-not-allowed'
                  : ''}"
              >
                <input
                  type="checkbox"
                  {checked}
                  {disabled}
                  onchange={() => toggleTag(tag.id)}
                  class="h-4 w-4 rounded border-rim text-accent accent-accent"
                />
                <span
                  class="min-w-0 flex-1 font-medium break-words text-ink-strong"
                >
                  {tag.name}
                </span>
                <span class="text-xs text-ink-muted">
                  {t(m.tagUsage, { count: tag.meditation_count })}
                </span>
              </label>
            {/each}
          </fieldset>
          {#if atLimit}
            <p class="text-sm text-ink-muted">{t(m.tagsLimitReached)}</p>
          {/if}
        {:else}
          <p class="text-sm text-ink-muted">{t(m.noTagsAvailable)}</p>
        {/if}

        {#if failure}
          <InlineMessage tone="error" role="alert">
            {t(failure.message, failure.params)}
          </InlineMessage>
        {/if}
      </div>

      <Dialog.Footer>
        <Button variant="ghost" disabled={busy} onclick={() => (open = false)}>
          {t(actionMessages.cancel)}
        </Button>
        <Button type="submit" variant="primary" {busy}>
          {t(actionMessages.save)}
        </Button>
      </Dialog.Footer>
    </form>
  </Dialog.Content>
</Dialog.Root>
