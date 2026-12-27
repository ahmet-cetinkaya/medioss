<!--
  @component
  Search and pick a meditation the program does not hold yet (spec 0017,
  FR-029). The search runs on the server over every meditation, by name,
  program and category, and the matches load in batches as the list is
  scrolled. Each card names the duration and the programs it belongs to.
-->
<script lang="ts">
  import { untrack } from "svelte";
  import { libraryUrl, type Meditation } from "$lib/api/meditation";
  import { failureMessage } from "$lib/api/failure";
  import LoadMore from "$lib/components/content/load-more.svelte";
  import RegionState from "$lib/components/feedback/region-state.svelte";
  import { Input } from "$lib/components/ui/input/index.js";
  import { formatDuration } from "$lib/i18n/formatting/duration-format";
  import { locale, t } from "$lib/i18n/locale.svelte";
  import { PagedList } from "$lib/list/paged-list.svelte";
  import { pausedSearch } from "$lib/list/paused-search.svelte";
  import {
    meditationAdminMessages as m,
    adminMessages,
  } from "./admin.messages";

  type Props = {
    id: string;
    programId: number;
    onPick: (meditation: Meditation) => void;
  };

  let { id, programId, onPick }: Props = $props();

  const list = new PagedList<Meditation>({ action: "library.load" });
  let search = $state("");
  const asked = pausedSearch(() => search);

  $effect(() => {
    const url = libraryUrl({ query: asked.text, notInProgram: programId });
    untrack(() => void list.start(url));
  });
</script>

<div class="grid grid-cols-1 gap-3">
  <Input
    id="{id}-search"
    type="search"
    bind:value={search}
    placeholder={t(m.searchMeditationsLabel)}
    aria-label={t(m.searchMeditationsLabel)}
  />
  <p class="text-sm text-ink-muted">{t(m.addFromLibraryHint)}</p>
  <div class="max-h-80 overflow-y-auto pe-1">
    <RegionState
      status={list.status}
      minHeight="6rem"
      errorMessage={t(
        failureMessage(list.failure, adminMessages.loadFailed).message,
      )}
      onRetry={() => void list.loadMore()}
      emptyTitle={t(m.pickerNoMatches)}
    >
      <ul id="{id}-list" class="grid grid-cols-1 gap-2">
        {#each list.items as meditation (meditation.id)}
          <li>
            <button
              type="button"
              class="focus-ring flex min-h-11 w-full flex-wrap items-center gap-2 rounded-tile border border-rim bg-surface-solid/50 p-3 text-start hover:bg-surface-solid/80"
              onclick={() => onPick(meditation)}
            >
              <span class="grid min-w-0 flex-[1_1_12rem] grid-cols-1 gap-0.5">
                <span class="font-medium break-words">{meditation.name}</span>
                <span class="text-sm text-ink-muted">
                  {formatDuration(
                    meditation.duration_ms,
                    locale.current,
                    "short",
                  )}
                  <span aria-hidden="true">·</span>
                  {#each meditation.programs ?? [] as program, i (program.id)}
                    {#if i > 0},{/if}
                    {program.title}
                  {:else}
                    {t(m.pickerNoProgram)}
                  {/each}
                </span>
              </span>
            </button>
          </li>
        {/each}
      </ul>
      <div class="pt-2">
        <LoadMore {list} name={t(m.meditationsName)} automatic />
      </div>
    </RegionState>
  </div>
</div>
