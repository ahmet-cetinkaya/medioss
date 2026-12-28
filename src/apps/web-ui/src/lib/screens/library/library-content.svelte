<!--
  @component
  Library content (FR-031–FR-037, PB-16, PB-19, spec 0014 and spec 0017).
  Programs are grouped by category, one sideways-scrolling row each, with a
  "Show all" button on each heading that picks that category in the dropdown.
  A chosen category lists its programs in a wrapping grid instead of a row.
  Both arrive in batches. When filters (search, tags) are active, matching
  meditations show as cards.
-->
<script lang="ts">
  import { cardCoverUrl } from "$lib/api/card-cover";
  import OverflowMenu from "$lib/components/ui/menu/overflow-menu.svelte";
  import OverflowItem from "$lib/components/ui/menu/overflow-item.svelte";
  import { downloadFile } from "$lib/download-file";
  import { onMount, tick, untrack } from "svelte";
  import {
    FAVORITE_PROGRAMS_URL,
    FAVORITES_URL,
    fetchCategoryChoices,
    fetchOfferedTags,
    libraryUrl,
    meditationDownloadUrl,
    programCoverUrl,
    programGroupKey,
    programGroupsUrl,
    programsUrl,
    type CategoryChoices,
    type Meditation,
    type Program,
    type ProgramGroupRow,
    type ProgramState,
    type TagLabel,
  } from "$lib/api/meditation";
  import { type ServerReason } from "$lib/api/server-reason";
  import { failureMessage, reasonOf } from "$lib/api/failure";
  import {
    cardRowClass,
    revealFocused,
  } from "$lib/components/content/card-row";
  import ContentCard from "$lib/components/content/content-card.svelte";
  import MeditationRow from "$lib/components/content/meditation-row.svelte";
  import { announce } from "$lib/components/feedback/announcer.svelte";
  import InlineMessage from "$lib/components/feedback/inline-message.svelte";
  import { actionMessages } from "$lib/i18n/common.messages";
  import RegionState from "$lib/components/feedback/region-state.svelte";
  import AppIcon from "$lib/components/icons/app-icon.svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import { contentMessages } from "$lib/components/content/content.messages";
  import LoadMore from "$lib/components/content/load-more.svelte";
  import { PagedList } from "$lib/list/paged-list.svelte";
  import { formatDuration } from "$lib/i18n/formatting/duration-format";
  import { locale, t } from "$lib/i18n/locale.svelte";
  import { libraryFilter } from "./library-filter.svelte";
  import { libraryQuery } from "$lib/library/library-query.svelte";
  import LibraryTagControl from "./library-tag-control.svelte";
  import { getActiveFilterParts } from "./library-filter-description";
  import { meditationProgressLabel } from "$lib/meditation/progress-label";
  import { ROUTES, playerHref } from "$lib/navigation/routes";
  import { session } from "$lib/session/session.svelte";
  import { favoriteProgramNames } from "./favorite-programs";
  import {
    categoryFilterOf,
    categoryIdOf,
    isCategoryFilter,
    shownFilter,
    type CategoryFilter,
    type LibraryFilter,
  } from "./library-groups";
  import LibraryProgramCard from "./library-program-card.svelte";
  import LibraryProgramRow from "./library-program-row.svelte";
  import { libraryMessages as m } from "./library.messages";

  let choices = $state<CategoryChoices | null>(null);
  let choicesFailure = $state<ServerReason | null>(null);

  const overview = new PagedList<ProgramGroupRow>({
    action: "programs.load",
    keyOf: programGroupKey,
  });
  const categoryList = new PagedList<Program>({ action: "programs.load" });

  const favorites = new PagedList<Meditation>({ action: "favorites.load" });
  const favoritePrograms = new PagedList<Program>({
    action: "programFavorites.load",
  });
  const results = new PagedList<Meditation>({ action: "library.load" });

  let offeredTags = $state<TagLabel[]>([]);
  let tagsFailure = $state<ServerReason | null>(null);
  /** The tags have been read, or could not be. */
  let tagsSettled = $state(false);

  const query = $derived(libraryQuery.query);
  // A tag in the address that is not offered is ignored (spec 0014, FR-016),
  // so only offered ids count as a filter. While the tags cannot be read, none
  // is taken for unknown.
  const tagIds = $derived(
    tagsFailure
      ? libraryQuery.tagIds
      : libraryQuery.tagIds.filter((id) =>
          offeredTags.some((tag) => tag.id === id),
        ),
  );
  const isFiltered = $derived(query !== "" || tagIds.length > 0);

  // The dropdown offers the categories that have programs.
  const offered = $derived.by(() => {
    if (!choices) return null;
    const options: { key: CategoryFilter; name: string | null }[] =
      choices.categories
        .filter((category) => category.program_count > 0)
        .map((category) => ({
          key: categoryFilterOf(category.id),
          name: category.name,
        }));
    if (choices.uncategorizedCount > 0)
      options.push({ key: categoryFilterOf(null), name: null });
    return options;
  });
  $effect(() => {
    libraryFilter.categories = offered;
  });

  const filter: LibraryFilter = $derived(
    shownFilter(libraryQuery.show, offered),
  );
  const chosenState: ProgramState | undefined = $derived(
    filter === "all" || filter === "favorites" || isCategoryFilter(filter)
      ? undefined
      : filter,
  );
  const chosenCategory = $derived(
    isCategoryFilter(filter)
      ? offered?.find((option) => option.key === filter)
      : undefined,
  );

  // Declared before the list effect, which then starts from the address.
  onMount(() => {
    // The shared store would otherwise keep the last visit's categories.
    libraryFilter.categories = null;
    const disconnect = libraryQuery.connect();
    void loadChoices();
    return disconnect;
  });

  // The list of the chosen view starts over whenever the choice changes.
  $effect(() => {
    if (isFiltered || filter === "favorites") return;
    const shown = filter;
    untrack(() => {
      if (isCategoryFilter(shown))
        void categoryList.start(programsUrl({ category: categoryIdOf(shown) }));
      else
        void overview.start(
          programGroupsUrl(shown === "all" ? undefined : shown),
        );
    });
  });

  const browseStatus = $derived(
    choicesFailure
      ? "error"
      : !offered
        ? "loading"
        : offered.length === 0
          ? "empty"
          : "ready",
  );
  const failureText = (
    failure: ServerReason | null,
    fallback: typeof m.loadFailed,
  ) => t(failureMessage(failure, fallback).message);

  // The failure stays until the tags are there: meanwhile no chosen tag is
  // taken for unknown.
  async function loadTags() {
    try {
      offeredTags = await fetchOfferedTags();
      tagsFailure = null;
    } catch (error) {
      tagsFailure = reasonOf(error);
    } finally {
      tagsSettled = true;
    }
  }

  async function loadChoices() {
    choices = null;
    choicesFailure = null;
    try {
      // Together: a tag in the address must be known when the lists show.
      const [loadedChoices] = await Promise.all([
        fetchCategoryChoices(),
        loadTags(),
      ]);
      choices = loadedChoices;
    } catch (error) {
      choicesFailure = reasonOf(error);
    }
  }

  // Re-read on every selection so a heart toggled in the Player shows up.
  $effect(() => {
    if (filter !== "favorites") return;
    untrack(() => {
      void favorites.start(FAVORITES_URL);
      void favoritePrograms.start(FAVORITE_PROGRAMS_URL);
    });
  });

  const resultsUrl = $derived(
    isFiltered && tagsSettled ? libraryUrl({ query, tagIds }) : null,
  );
  // The results start over with every choice; the list drops a late answer.
  $effect(() => {
    const url = resultsUrl;
    if (url !== null) untrack(() => void searchFor(url));
  });

  async function searchFor(url: string) {
    await results.start(url);
    // Only the choice still shown is announced.
    if (url === resultsUrl && results.total !== undefined)
      announce(t(m.resultCount, { count: results.total }));
  }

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
    libraryQuery.choose(key);
    await tick();
    document.getElementById(`library-group-${key}`)?.focus();
  }

  const programsLine = (meditation: Meditation) => {
    const names = favoriteProgramNames(meditation.programs);
    if (names === null) return null;
    const message =
      (meditation.programs?.length ?? 0) > 1
        ? m.favoritePrograms
        : m.favoriteProgram;
    return t(message, { names });
  };

  const adminHref = `/admin/meditations/`;

  const activeFilterDescription = $derived.by(() => {
    const parts = getActiveFilterParts(query, tagIds, offeredTags);
    return parts.join(", ");
  });
</script>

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
            ? cardCoverUrl(programCoverUrl(meditation.program_id))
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
  {#if tagsFailure}
    <div class="flex flex-wrap items-center gap-3">
      <InlineMessage tone="error" role="alert">
        {failureText(tagsFailure, m.tagsFailed)}
      </InlineMessage>
      <Button variant="secondary" onclick={() => void loadTags()}>
        {t(actionMessages.retry)}
      </Button>
    </div>
  {/if}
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
      {#if results.status !== "empty"}
        {@render clearFiltersButton()}
      {/if}
    </div>
    <RegionState
      status={results.status}
      minHeight="16rem"
      errorMessage={failureText(results.failure, m.searchFailed)}
      onRetry={() => {
        if (resultsUrl) void searchFor(resultsUrl);
      }}
      emptyTitle={t(m.noFiltersMatchTitle)}
      emptyText={activeFilterDescription
        ? `${t(m.noFiltersMatchText)} (${activeFilterDescription})`
        : t(m.noFiltersMatchText)}
    >
      {#snippet emptyAction()}
        {@render clearFiltersButton()}
      {/snippet}
      <div class="flex flex-col gap-8">
        {@render meditationCards(results.items)}
        <LoadMore
          list={results}
          name={t(m.resultsName)}
          summary={results.total === undefined
            ? undefined
            : t(m.resultCount, { count: results.total })}
          automatic
        />
      </div>
    </RegionState>
  </section>
{:else}
  <RegionState
    status={browseStatus}
    minHeight="20rem"
    label={t(m.programsLabel)}
    headingLevel={2}
    errorMessage={failureText(choicesFailure, m.loadFailed)}
    onRetry={() => void loadChoices()}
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
              status={favoritePrograms.status}
              minHeight="12rem"
              errorMessage={failureText(
                favoritePrograms.failure,
                m.favoriteProgramsFailed,
              )}
              onRetry={() => void favoritePrograms.loadMore()}
              emptyTitle={t(m.favoriteProgramsEmptyTitle)}
              emptyText={t(m.favoriteProgramsEmptyText)}
            >
              <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
              <ul class={cardRowClass} onfocusin={revealFocused}>
                {#each favoritePrograms.items as program (program.id)}
                  <li class={itemClass}>
                    <LibraryProgramCard {program} />
                  </li>
                {/each}
                <LoadMore
                  list={favoritePrograms}
                  name={t(m.favoriteProgramsHeading)}
                  row
                  automatic
                />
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
              status={favorites.status}
              minHeight="12rem"
              errorMessage={failureText(favorites.failure, m.favoritesFailed)}
              onRetry={() => void favorites.loadMore()}
              emptyTitle={t(m.favoritesEmptyTitle)}
              emptyText={t(m.favoritesEmptyText)}
            >
              <div class="flex flex-col gap-4">
                {@render favoriteRows(favorites.items)}
                <LoadMore
                  list={favorites}
                  name={t(m.favoriteMeditationsHeading)}
                  automatic
                />
              </div>
            </RegionState>
          </section>
        </div>
      {:else if isCategoryFilter(filter)}
        {@const name = chosenCategory?.name ?? t(m.uncategorized)}
        <section
          aria-labelledby="library-group-{filter}"
          class="flex flex-col gap-4"
        >
          <h2
            id="library-group-{filter}"
            tabindex="-1"
            class="min-w-0 text-heading break-words text-ink-strong outline-none"
          >
            {name}
          </h2>
          <RegionState
            status={categoryList.status}
            minHeight="16rem"
            errorMessage={failureText(categoryList.failure, m.loadFailed)}
            onRetry={() => void categoryList.loadMore()}
            emptyTitle={t(m.filterEmptyTitle)}
            emptyText={t(m.filterEmptyText)}
          >
            <div class="flex flex-col gap-8">
              <ul class={gridClass}>
                {#each categoryList.items as program (program.id)}
                  <li class={gridItemClass}>
                    <LibraryProgramCard {program} />
                  </li>
                {/each}
              </ul>
              <LoadMore list={categoryList} {name} automatic />
            </div>
          </RegionState>
        </section>
      {:else}
        <RegionState
          status={overview.status === "empty" ? "ready" : overview.status}
          minHeight="16rem"
          errorMessage={failureText(overview.failure, m.loadFailed)}
          onRetry={() => void overview.loadMore()}
        >
          <div class="flex flex-col gap-8">
            {#if overview.status === "empty"}
              <p class="text-ink-muted" role="status">
                <span class="font-medium text-ink-strong">
                  {t(m.filterEmptyTitle)}
                </span>
                {t(m.filterEmptyText)}
              </p>
            {/if}
            {#each overview.items as group (programGroupKey(group))}
              <LibraryProgramRow
                {group}
                state={chosenState}
                onShowAll={filter === "all"
                  ? (key) => void showCategory(key)
                  : undefined}
              />
            {/each}
            <LoadMore list={overview} name={t(m.categoriesLabel)} automatic />
          </div>
        </RegionState>
      {/if}
    </div>
  </RegionState>
{/if}

{#snippet adminLink()}
  <Button variant="secondary" href={adminHref}>
    {t(m.openAdmin)}
  </Button>
{/snippet}
