<!-- @component Meditations that belong to no program, with play / edit / assign / delete actions. -->
<script lang="ts">
  import type { Meditation } from "$lib/api/meditation";
  import { failureMessage } from "$lib/api/failure";
  import LoadMore from "$lib/components/content/load-more.svelte";
  import InlineMessage from "$lib/components/feedback/inline-message.svelte";
  import RegionState from "$lib/components/feedback/region-state.svelte";
  import type { PagedList } from "$lib/list/paged-list.svelte";
  import OverflowItem from "$lib/components/ui/menu/overflow-item.svelte";
  import OverflowMenu from "$lib/components/ui/menu/overflow-menu.svelte";
  import { Panel } from "$lib/components/ui/panel/index.js";
  import { actionMessages } from "$lib/i18n/common.messages";
  import { formatDuration } from "$lib/i18n/formatting/duration-format";
  import { locale, t } from "$lib/i18n/locale.svelte";
  import { playerHref } from "$lib/navigation/routes";
  import {
    adminMessages,
    meditationAdminMessages as m,
  } from "./admin.messages";

  let {
    id,
    list,
    savedOutOfView,
    onAssign,
    onEditDescription,
    onRename,
    onDelete,
    onManageTags,
  }: {
    id: string;
    list: PagedList<Meditation>;
    /** The name of a renamed meditation that is not in the loaded part. */
    savedOutOfView: string | null;
    onAssign: (meditation: Meditation) => void;
    onEditDescription: (meditation: Meditation) => void;
    onRename: (meditation: Meditation) => void;
    onDelete: (meditation: Meditation) => void;
    onManageTags: (meditation: Meditation) => void;
  } = $props();
</script>

<Panel aria-labelledby="{id}-unassigned-heading">
  {#snippet heading()}
    <h2 id="{id}-unassigned-heading" class="text-heading text-ink-strong">
      {t(m.unassignedHeading)}
    </h2>
  {/snippet}
  {#if savedOutOfView}
    <InlineMessage
      tone="info"
      class="sticky top-2 z-10 mb-3 rounded-tile bg-surface-solid p-3"
    >
      {t(m.savedMeditationOutOfView, { title: savedOutOfView })}
    </InlineMessage>
  {/if}
  <RegionState
    status={list.status}
    minHeight="6rem"
    errorMessage={t(
      failureMessage(list.failure, adminMessages.loadFailed).message,
    )}
    onRetry={() => void list.loadMore()}
  >
    <ul class="grid grid-cols-1 gap-3">
      {#each list.items as meditation (meditation.id)}
        <li
          class="flex flex-wrap items-center gap-2 rounded-tile bg-surface-solid/50 p-2 ps-4"
        >
          <div class="grid min-w-0 flex-[1_1_12rem] grid-cols-1 gap-0.5">
            <span class="font-medium break-words text-ink-strong">
              {meditation.name}
            </span>
            <span class="text-sm text-ink-muted">
              {formatDuration(meditation.duration_ms, locale.current, "short")}
            </span>
            {#if meditation.tags && meditation.tags.length > 0}
              <div class="flex flex-wrap gap-1 mt-1">
                {#each meditation.tags as tag (tag.id)}
                  <span
                    class="rounded bg-surface-solid px-1.5 py-0.5 text-xs text-ink-muted"
                  >
                    {tag.name}
                  </span>
                {/each}
              </div>
            {/if}
          </div>
          <OverflowMenu
            label={t(m.meditationActions, { name: meditation.name })}
          >
            <OverflowItem
              label={t(actionMessages.play)}
              icon="play"
              onclick={() => (window.location.href = playerHref(meditation.id))}
            />
            <OverflowItem
              label={t(m.manageTags)}
              icon="books"
              onclick={() => onManageTags(meditation)}
            />
            <OverflowItem
              label={t(m.assignToProgram)}
              icon="plus"
              onclick={() => onAssign(meditation)}
            />
            <OverflowItem
              label={t(m.renameMeditationItem)}
              icon="pencil-simple"
              onclick={() => onRename(meditation)}
            />
            <OverflowItem
              label={t(m.editDescriptionTitle)}
              icon="pencil-simple"
              onclick={() => onEditDescription(meditation)}
            />
            <OverflowItem
              label={t(m.deleteMeditationItem)}
              icon="trash"
              destructive
              onclick={() => onDelete(meditation)}
            />
          </OverflowMenu>
        </li>
      {/each}
    </ul>
    <div class="mt-4">
      <LoadMore {list} name={t(m.unassignedHeading)} automatic />
    </div>
  </RegionState>
</Panel>
