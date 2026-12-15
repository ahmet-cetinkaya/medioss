<!--
  @component
  Library content (FR-031–FR-037, PB-16, PB-19, spec 0014). Programs are grouped by
  category, one sideways-scrolling row each, with a "Show all" button on each
  heading that picks that category in the dropdown. A chosen category lists
  its programs in a wrapping grid instead of a row. When filters (search,
  tags) are active, matching meditations show as cards.
-->
<script lang="ts">
  import OverflowMenu from "$lib/components/ui/menu/overflow-menu.svelte";
  import OverflowItem from "$lib/components/ui/menu/overflow-item.svelte";
  import { downloadFile } from "$lib/download-file";
  import { onMount, tick } from "svelte";
  import {
    fetchCategories,
    fetchFavorites,
    fetchFavoritePrograms,
    fetchLibrary,
    fetchPrograms,
    fetchOfferedTags,
    meditationDownloadUrl,
    programCoverUrl,
    type Category,
    type Meditation,
    type Program,
    type TagLabel,
  } from "$lib/api/meditation";
  import { type ServerReason } from "$lib/api/server-reason";
  import { failureMessage, reasonOf } from "$lib/api/failure";
  import ContentCard from "$lib/components/content/content-card.svelte";
  import MeditationRow from "$lib/components/content/meditation-row.svelte";
  import { announce } from "$lib/components/feedback/announcer.svelte";
  import RegionState from "$lib/components/feedback/region-state.svelte";
  import AppIcon from "$lib/components/icons/app-icon.svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import { contentMessages } from "$lib/components/content/content.messages";
  import { formatDuration } from "$lib/i18n/formatting/duration-format";
  import { locale, t } from "$lib/i18n/locale.svelte";
  import { libraryFilter } from "./library-filter.svelte";
  import { libraryQuery } from "$lib/library/library-query.svelte";
  import LibraryTagControl from "./library-tag-control.svelte";
  import { getActiveFilterParts } from "./library-filter-description";
  import {
    meditationProgressLabel,
    programProgressLabel,
  } from "$lib/meditation/progress-label";
  import { ROUTES, playerHref } from "$lib/navigation/routes";
  import { session } from "$lib/session/session.svelte";
  import { favoriteProgramNames } from "./favorite-programs";
  import {
    filterGroups,
    groupPrograms,
    isCategoryFilter,
    type CategoryFilter,
  } from "./library-groups";
  import { libraryMessages as m } from "./library.messages";

  let programs = $state<Program[] | null>(null);
  let categories = $state<Category[]>([]);
  let groupsFailure = $state<ServerReason | null>(null);
  const filter = $derived(libraryFilter.value);

  let favorites = $state<Meditation[] | null>(null);
  let favoritesFailure = $state<ServerReason | null>(null);

  let favoritePrograms = $state<Program[] | null>(null);
  let favoriteProgramsFailure = $state<ServerReason | null>(null);

  let results = $state<Meditation[] | null>(null);
  let searchFailure = $state<ServerReason | null>(null);
  let searchRequest = 0;

  let offeredTags = $state<TagLabel[]>([]);

  const query = $derived(libraryQuery.query);
  // A tag in the address that is not offered is ignored (spec 0014, FR-016),
  // so only offered ids count as a filter.
  const tagIds = $derived(
    libraryQuery.tagIds.filter((id) =>
      offeredTags.some((tag) => tag.id === id),
    ),
  );
  const isFiltered = $derived(query !== "" || tagIds.length > 0);

  const groups = $derived(programs ? groupPrograms(programs, categories) : []);
  const visibleGroups = $derived(
    filter === "favorites" ? [] : filterGroups(groups, filter),
  );
  // A chosen category lists all its programs in a wrapping grid; otherwise
  // each group is one row that scrolls sideways.
  const showingCategory = $derived(isCategoryFilter(filter));

  // The dropdown offers the categories that have programs.
  $effect(() => {
    libraryFilter.categories = groups.map((group) => ({
      key: group.key,
      name: group.category?.name ?? null,
    }));
  });

  const favoritesStatus = $derived(
    favoritesFailure
      ? "error"
      : !favorites
        ? "loading"
        : favorites.length === 0
          ? "empty"
          : "ready",
  );
  const favoriteProgramsStatus = $derived(
    favoriteProgramsFailure
      ? "error"
      : !favoritePrograms
        ? "loading"
        : favoritePrograms.length === 0
          ? "empty"
          : "ready",
  );
  const groupsStatus = $derived(
    groupsFailure
      ? "error"
      : !programs
        ? "loading"
        : programs.length === 0
          ? "empty"
          : "ready",
  );
  const searchStatus = $derived(
    searchFailure
      ? "error"
      : !results
        ? "loading"
        : results.length === 0
          ? "empty"
          : "ready",
  );

  const failureText = (
    failure: ServerReason | null,
    fallback: typeof m.loadFailed,
  ) => t(failureMessage(failure, fallback).message);

  async function loadGroups() {
    programs = null;
    groupsFailure = null;
    try {
      const [loadedPrograms, loadedCategories, loadedTags] = await Promise.all([
        fetchPrograms(),
        fetchCategories(),
        fetchOfferedTags().catch(() => [] as TagLabel[]),
      ]);
      categories = loadedCategories;
      programs = loadedPrograms;
      offeredTags = loadedTags;
    } catch (error) {
      groupsFailure = reasonOf(error);
    }
  }

  async function loadFavorites() {
    favorites = null;
    favoritesFailure = null;
    try {
      favorites = await fetchFavorites();
    } catch (error) {
      favoritesFailure = reasonOf(error);
    }
  }

  async function loadFavoritePrograms() {
    favoritePrograms = null;
    favoriteProgramsFailure = null;
    try {
      favoritePrograms = await fetchFavoritePrograms();
    } catch (error) {
      favoriteProgramsFailure = reasonOf(error);
    }
  }

  async function search(q: string, tags: readonly number[]) {
    const id = ++searchRequest;
    results = null;
    searchFailure = null;
    if (!q && tags.length === 0) return;
    try {
      const found = await fetchLibrary({
        query: q,
        tagIds: tags,
      });
      if (id !== searchRequest) return;
      results = found;
      announce(t(m.resultCount, { count: found.length }));
    } catch (error) {
      if (id === searchRequest) searchFailure = reasonOf(error);
    }
  }

  // Re-read on every selection so a heart toggled in the Player shows up.
  $effect(() => {
    if (filter === "favorites") {
      void loadFavorites();
      void loadFavoritePrograms();
    }
  });

  onMount(() => {
    // Like the other pages, every visit starts on "All"; the shared store
    // would otherwise keep the last choice across navigations.
    libraryFilter.value = "all";
    void loadGroups();
    return libraryQuery.connect();
  });

  $effect(() => {
    void search(query, tagIds);
  });

  // One horizontally scrolling row per category: cards keep their natural
  // width and pack from the left, so a short row never stretches. Negative
  // margin + padding keep focus rings and elevation unclipped.
  const rowClass =
    "-mx-2 flex scroll-px-2 snap-x snap-proximity gap-4 overflow-x-auto px-2 py-2";
  const itemClass = "w-48 shrink-0 snap-start";
  // A chosen category wraps instead: the same tile width, flowing down the page.
  const gridClass = "flex flex-wrap gap-4";
  const gridItemClass = "w-48 min-w-0";
  // A flex-wrap item has no width of its own, so without one the card shrinks
  // to its minimum content width; the cards are designed for the w-48 tile.
  const resultItemClass = "w-48 min-w-0";

  // The button that was pressed is gone once the category is chosen, so
  // focus moves to that category's heading.
  async function showCategory(key: CategoryFilter) {
    libraryFilter.value = key;
    await tick();
    document.getElementById(`library-group-${key}`)?.focus();
  }

  // Browsers skip scrolling a partly visible focus target, so a Tab into a
  // half-clipped card would leave it half-clipped. Bring it fully into view.
  const revealFocused = (event: FocusEvent) =>
    (event.target as HTMLElement)
      .closest("li")
      ?.scrollIntoView({ inline: "nearest", block: "nearest" });

  const programsLine = (meditation: Meditation) => {
    const names = favoriteProgramNames(meditation.programs);
    if (names === null) return null;
    const message =
      (meditation.programs?.length ?? 0) > 1
        ? m.favoritePrograms
        : m.favoriteProgram;
    return t(message, { names });
  };

  const programHref = (id: number) => `${ROUTES.program.path}?id=${id}`;
  const adminHref = `/admin/meditations/`;

  const activeFilterDescription = $derived.by(() => {
    const parts = getActiveFilterParts(query, tagIds, offeredTags);
    return parts.join(", ");
  });
</script>

{#snippet programCard(program: Program)}
  <ContentCard
    aspect="3/4"
    overlay
    class="max-w-48"
    href={programHref(program.id)}
    title={program.title}
    progress={program.progress}
    progressLabel={programProgressLabel(program.progress, locale.current) ??
      undefined}
    coverUrl={program.has_cover ? programCoverUrl(program.id) : null}
    artworkSeed={program.id}
    artworkCategory="meditation"
    completed={program.progress >= 1}
    favorite={program.favorite}
    favoriteLabel={t(contentMessages.favorite)}
  />
{/snippet}

{#snippet meditationCards(list: Meditation[])}
  <ul class="flex flex-wrap gap-4">
    {#each list as meditation (meditation.id)}
      <li class={resultItemClass}>
        <ContentCard
          compact
          aspect="3/4"
          overlay
          class="max-w-48"
          href={playerHref(meditation.id)}
          title={meditation.name}
          meta={[
            formatDuration(meditation.duration_ms, locale.current, "short"),
            meditation.tags?.map((tag) => tag.name).join(", "),
          ].filter((item): item is string => Boolean(item))}
          progress={meditation.completed
            ? 1
            : meditation.progress_percent / 100}
          progressLabel={meditationProgressLabel(meditation, locale.current) ??
            undefined}
          coverUrl={meditation.program_has_cover && meditation.program_id
            ? programCoverUrl(meditation.program_id)
            : null}
          artworkSeed={meditation.id}
          artworkCategory="meditation"
          completed={meditation.completed}
          favorite={meditation.favorite}
          favoriteLabel={t(contentMessages.favorite)}
        >
          {#snippet actions()}
            <OverflowMenu
              label={t(m.moreActionsFor, { name: meditation.name })}
            >
              <OverflowItem
                icon="download-simple"
                label={t(m.downloadNamed, { name: meditation.name })}
                onclick={() =>
                  downloadFile(meditationDownloadUrl(meditation.id))}
              />
            </OverflowMenu>
          {/snippet}
        </ContentCard>
      </li>
    {/each}
  </ul>
{/snippet}

{#snippet favoriteRows(list: Meditation[])}
  <ul class="flex flex-col gap-3">
    {#each list as meditation (meditation.id)}
      <li class="min-w-0">
        <MeditationRow
          title={meditation.name}
          meta={[
            formatDuration(meditation.duration_ms, locale.current, "short"),
            meditationProgressLabel(meditation, locale.current),
          ]
            .filter((part): part is string => part !== null)
            .join(" • ")}
          detail={programsLine(meditation)}
          playLabel={t(contentMessages.play, { title: meditation.name })}
          playHref={playerHref(meditation.id)}
          favorite={meditation.favorite}
          favoriteLabel={t(contentMessages.favorite)}
        />
      </li>
    {/each}
  </ul>
{/snippet}

{#snippet clearFiltersButton()}
  <Button variant="secondary" onclick={libraryQuery.clearAll}>
    <AppIcon name="x" size={18} />
    {t(m.clearFilters)}
  </Button>
{/snippet}

<div class="mb-6 flex flex-col gap-4">
  <LibraryTagControl tags={offeredTags} />
</div>

{#if isFiltered}
  <section
    aria-labelledby="library-results-heading"
    class="flex flex-col gap-6"
  >
    <div class="flex flex-wrap items-center justify-between gap-3">
      <h2
        id="library-results-heading"
        class="text-heading break-words text-ink-strong"
      >
        {query ? t(m.resultsHeading, { query }) : t(m.filteredHeading)}
      </h2>
      {#if searchStatus !== "empty"}
        {@render clearFiltersButton()}
      {/if}
    </div>
    <RegionState
      status={searchStatus}
      minHeight="16rem"
      errorMessage={failureText(searchFailure, m.searchFailed)}
      onRetry={() => void search(query, tagIds)}
      emptyTitle={t(m.noFiltersMatchTitle)}
      emptyText={activeFilterDescription
        ? `${t(m.noFiltersMatchText)} (${activeFilterDescription})`
        : t(m.noFiltersMatchText)}
    >
      {#snippet emptyAction()}
        {@render clearFiltersButton()}
      {/snippet}
      {@render meditationCards(results ?? [])}
    </RegionState>
  </section>
{:else}
  <RegionState
    status={groupsStatus}
    minHeight="20rem"
    label={t(m.programsLabel)}
    headingLevel={2}
    errorMessage={failureText(groupsFailure, m.loadFailed)}
    onRetry={() => void loadGroups()}
    emptyTitle={t(m.emptyTitle)}
    emptyText={t(m.emptyText)}
    emptyAction={session.isAdmin ? adminLink : undefined}
  >
    <div class="flex flex-col gap-8">
      {#if filter === "favorites"}
        <div class="flex flex-col gap-10">
          <section
            aria-labelledby="favorite-programs-heading"
            class="flex flex-col gap-4"
          >
            <h2
              id="favorite-programs-heading"
              class="text-heading text-ink-strong"
            >
              {t(m.favoriteProgramsHeading)}
            </h2>
            <RegionState
              status={favoriteProgramsStatus}
              minHeight="12rem"
              errorMessage={failureText(
                favoriteProgramsFailure,
                m.favoriteProgramsFailed,
              )}
              onRetry={() => void loadFavoritePrograms()}
              emptyTitle={t(m.favoriteProgramsEmptyTitle)}
              emptyText={t(m.favoriteProgramsEmptyText)}
            >
              <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
              <ul class={rowClass} onfocusin={revealFocused}>
                {#each favoritePrograms ?? [] as program (program.id)}
                  <li class={itemClass}>
                    {@render programCard(program)}
                  </li>
                {/each}
              </ul>
            </RegionState>
          </section>

          <section
            aria-labelledby="favorite-meditations-heading"
            class="flex flex-col gap-4"
          >
            <h2
              id="favorite-meditations-heading"
              class="text-heading text-ink-strong"
            >
              {t(m.favoriteMeditationsHeading)}
            </h2>
            <RegionState
              status={favoritesStatus}
              minHeight="12rem"
              errorMessage={failureText(favoritesFailure, m.favoritesFailed)}
              onRetry={() => void loadFavorites()}
              emptyTitle={t(m.favoritesEmptyTitle)}
              emptyText={t(m.favoritesEmptyText)}
            >
              {@render favoriteRows(favorites ?? [])}
            </RegionState>
          </section>
        </div>
      {:else if visibleGroups.length === 0}
        <p class="text-ink-muted" role="status">
          <span class="font-medium text-ink-strong">
            {t(m.filterEmptyTitle)}
          </span>
          {t(m.filterEmptyText)}
        </p>
      {/if}
      {#each visibleGroups as group (group.key)}
        {@const name = group.category?.name ?? t(m.uncategorized)}
        <section
          aria-labelledby="library-group-{group.key}"
          class="flex flex-col gap-4"
        >
          <div class="flex items-center justify-between gap-3">
            <h2
              id="library-group-{group.key}"
              tabindex="-1"
              class="text-heading break-words text-ink-strong outline-none"
            >
              {name}
            </h2>
            {#if filter === "all"}
              <Button
                variant="ghost"
                size="sm"
                aria-label={t(m.showAllIn, { name })}
                onclick={() => void showCategory(group.key)}
              >
                {t(m.showAll)}
              </Button>
            {/if}
          </div>
          {#if showingCategory}
            <ul class={gridClass}>
              {#each group.programs as program (program.id)}
                <li class={gridItemClass}>
                  {@render programCard(program)}
                </li>
              {/each}
            </ul>
          {:else}
            <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
            <ul class={rowClass} onfocusin={revealFocused}>
              {#each group.programs as program (program.id)}
                <li class={itemClass}>
                  {@render programCard(program)}
                </li>
              {/each}
            </ul>
          {/if}
        </section>
      {/each}
    </div>
  </RegionState>
{/if}

{#snippet adminLink()}
  <Button variant="secondary" href={adminHref}>
    {t(m.openAdmin)}
  </Button>
{/snippet}
