<!-- @component Programs panel: category-grouped program cards with an overflow menu. -->
<script lang="ts">
  import { cardCoverUrl } from "$lib/api/card-cover";
  import { programCoverUrl, type Program } from "$lib/api/meditation";
  import { failureMessage } from "$lib/api/failure";
  import LoadMore from "$lib/components/content/load-more.svelte";
  import InlineMessage from "$lib/components/feedback/inline-message.svelte";
  import RegionState from "$lib/components/feedback/region-state.svelte";
  import type { PagedList } from "$lib/list/paged-list.svelte";
  import ContentCard from "$lib/components/content/content-card.svelte";
  import AppIcon from "$lib/components/icons/app-icon.svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import OverflowItem from "$lib/components/ui/menu/overflow-item.svelte";
  import OverflowMenu from "$lib/components/ui/menu/overflow-menu.svelte";
  import { Panel } from "$lib/components/ui/panel/index.js";
  import { t } from "$lib/i18n/locale.svelte";
  import type { groupPrograms } from "$lib/screens/library/library-groups";
  import {
    adminMessages,
    meditationAdminMessages as m,
  } from "./admin.messages";

  let {
    id,
    list,
    groups,
    hasAny,
    savedOutOfView,
    selectedId,
    coverVersion,
    headingElement = $bindable(null),
    onAdd,
    onSelect,
    onEdit,
    onAddMeditation,
    onUpload,
    onDelete,
  }: {
    id: string;
    list: PagedList<Program>;
    groups: ReturnType<typeof groupPrograms>;
    /** Whether there is any program at all, shown or filtered away. */
    hasAny: boolean;
    /** The title of a saved program that is not in the loaded part. */
    savedOutOfView: string | null;
    selectedId: number | null;
    coverVersion: (programId: number) => number;
    headingElement: HTMLElement | null;
    onAdd: () => void;
    onSelect: (program: Program) => void;
    onEdit: (program: Program) => void;
    onAddMeditation: (program: Program) => void;
    onUpload: (program: Program) => void;
    onDelete: (program: Program) => void;
  } = $props();
</script>

<Panel aria-labelledby="{id}-programs-heading">
  {#snippet heading()}
    <div class="flex flex-wrap items-center justify-between gap-3">
      <h2
        id="{id}-programs-heading"
        bind:this={headingElement}
        tabindex="-1"
        class="text-heading text-ink-strong outline-none"
      >
        {t(m.programsHeading)}
      </h2>
      <Button variant="secondary" onclick={onAdd}>
        <AppIcon name="plus" size={20} />
        {t(m.addProgram)}
      </Button>
    </div>
  {/snippet}
  <!-- Sticky: an edited card may have left the view far down the list. -->
  {#if savedOutOfView}
    <InlineMessage
      tone="info"
      class="sticky top-2 z-10 mb-3 rounded-tile bg-surface-solid p-3"
    >
      {t(m.savedOutOfView, { title: savedOutOfView })}
    </InlineMessage>
  {/if}
  <RegionState
    status={list.status === "empty" ? "ready" : list.status}
    minHeight="12rem"
    errorMessage={t(
      failureMessage(list.failure, adminMessages.loadFailed).message,
    )}
    onRetry={() => void list.loadMore()}
  >
    {#if list.status !== "empty"}
      <!-- Library-sized cards (w-44/sm:w-48, 3:4 artwork) grouped by
         category like the Library screen; the overflow menu sits at
         the card's top-end corner. -->
      <div class="flex flex-col gap-6">
        {#each groups as group (group.key)}
          <section
            aria-labelledby="{id}-group-{group.key}"
            class="flex flex-col gap-3"
          >
            <h3 id="{id}-group-{group.key}" class="font-medium text-ink-strong">
              {group.category?.name ?? t(m.uncategorized)}
            </h3>
            <ul class="flex flex-wrap gap-4">
              {#each group.programs as program (program.id)}
                <li class="relative flex w-44 flex-col sm:w-48">
                  <ContentCard
                    aspect="3/4"
                    headingLevel={4}
                    ariaLabel={t(m.selectProgram, { title: program.title })}
                    current={program.id === selectedId}
                    onselect={() => onSelect(program)}
                    title={program.title}
                    meta={[program.description || t(m.noProgramDescription)]}
                    coverUrl={program.has_cover
                      ? cardCoverUrl(
                          programCoverUrl(program.id, coverVersion(program.id)),
                        )
                      : null}
                    artworkSeed={program.id}
                    artworkCategory="meditation"
                  />
                  <div class="absolute end-0 top-0">
                    <OverflowMenu
                      label={t(m.programActions, {
                        title: program.title,
                      })}
                    >
                      <OverflowItem
                        label={t(m.editProgram)}
                        icon="pencil-simple"
                        onclick={() => onEdit(program)}
                      />
                      <OverflowItem
                        label={t(m.addMeditationItem)}
                        icon="plus"
                        onclick={() => onAddMeditation(program)}
                      />
                      <OverflowItem
                        label={t(m.uploadItem)}
                        icon="upload-simple"
                        onclick={() => onUpload(program)}
                      />
                      <OverflowItem
                        label={t(m.deleteProgramItem)}
                        icon="trash"
                        destructive
                        onclick={() => onDelete(program)}
                      />
                    </OverflowMenu>
                  </div>
                </li>
              {/each}
            </ul>
          </section>
        {/each}
      </div>
      <div class="mt-4">
        <LoadMore {list} name={t(m.programsHeading)} />
      </div>
    {:else}
      <p class="text-sm text-ink-muted">
        {t(hasAny ? m.programsFilteredEmpty : m.noPrograms)}
      </p>
    {/if}
  </RegionState>
</Panel>
