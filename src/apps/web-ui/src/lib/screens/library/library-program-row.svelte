<!--
  @component
  One category row of the overview. It starts from the programs that arrived
  with the row and loads further ones as it is scrolled sideways (spec 0017,
  FR-020).
-->
<script lang="ts">
  import { untrack } from "svelte";
  import {
    programsUrl,
    type Program,
    type ProgramGroupRow,
    type ProgramState,
  } from "$lib/api/meditation";
  import {
    cardRowClass,
    revealFocused,
  } from "$lib/components/content/card-row";
  import LoadMore from "$lib/components/content/load-more.svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import { t } from "$lib/i18n/locale.svelte";
  import { PagedList } from "$lib/list/paged-list.svelte";
  import { categoryFilterOf, type CategoryFilter } from "./library-groups";
  import LibraryProgramCard from "./library-program-card.svelte";
  import { libraryMessages as m } from "./library.messages";

  const ROW_BATCH = 12;

  type Props = {
    group: ProgramGroupRow;
    state?: ProgramState;
    /** Offered on the unfiltered overview only. */
    onShowAll?: (key: CategoryFilter) => void;
  };

  let { group, state, onShowAll }: Props = $props();

  const list = new PagedList<Program>({
    action: "programs.load",
    limit: ROW_BATCH,
  });
  // The row is keyed by category, so it is seeded once and grows from there.
  untrack(() =>
    list.seed(
      programsUrl({ state, category: group.category?.id ?? "none" }),
      group.programs,
    ),
  );

  const key = $derived(categoryFilterOf(group.category?.id ?? null));
  const name = $derived(group.category?.name ?? t(m.uncategorized));
</script>

<section aria-labelledby="library-group-{key}" class="flex flex-col gap-4">
  <div class="flex items-center justify-between gap-3">
    <h2
      id="library-group-{key}"
      tabindex="-1"
      class="min-w-0 text-heading break-words text-ink-strong outline-none"
    >
      {name}
    </h2>
    {#if onShowAll}
      <Button
        variant="ghost"
        size="sm"
        class="shrink-0"
        aria-label={t(m.showAllIn, { name })}
        onclick={() => onShowAll(key)}
      >
        {t(m.showAll)}
      </Button>
    {/if}
  </div>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <ul class={cardRowClass} onfocusin={revealFocused}>
    {#each list.items as program (program.id)}
      <li class="w-48 shrink-0 snap-start">
        <LibraryProgramCard {program} />
      </li>
    {/each}
    <LoadMore {list} {name} row automatic />
  </ul>
</section>
