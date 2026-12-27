<!--
  @component
  Search and pick one program (spec 0017, FR-029 and A11). The search runs on
  the server over every program, and the matches load in batches as the list
  is scrolled.
-->
<script lang="ts">
  import { untrack } from "svelte";
  import { programsUrl, type Program } from "$lib/api/meditation";
  import { failureMessage } from "$lib/api/failure";
  import LoadMore from "$lib/components/content/load-more.svelte";
  import RegionState from "$lib/components/feedback/region-state.svelte";
  import { Input } from "$lib/components/ui/input/index.js";
  import { t } from "$lib/i18n/locale.svelte";
  import { PagedList } from "$lib/list/paged-list.svelte";
  import {
    meditationAdminMessages as m,
    adminMessages,
  } from "./admin.messages";

  type Props = {
    id: string;
    /** Leaves out the programs that already hold this meditation. */
    notContaining?: number;
    /** The chosen program, for a picker that keeps its choice. */
    selectedId?: number;
    /** Shown when there is no program to offer at all. */
    emptyText: string;
    onPick: (program: Program) => void;
  };

  let { id, notContaining, selectedId, emptyText, onPick }: Props = $props();

  /** The server is asked once the typing pauses for this long. */
  const SEARCH_DELAY_MS = 200;

  const list = new PagedList<Program>({ action: "programs.load" });
  let search = $state("");
  let asked = $state("");

  $effect(() => {
    const text = search.trim();
    // Clearing the field shows everything at once.
    if (text === "") {
      asked = "";
      return;
    }
    const timer = setTimeout(() => (asked = text), SEARCH_DELAY_MS);
    return () => clearTimeout(timer);
  });

  $effect(() => {
    const url = programsUrl({
      search: asked || undefined,
      notContaining,
    });
    untrack(() => void list.start(url));
  });
</script>

<div class="grid grid-cols-1 gap-3">
  <Input
    id="{id}-search"
    type="search"
    bind:value={search}
    onkeydown={(event) => {
      // The picker stands inside a form; Enter must not send it.
      if (event.key === "Enter") event.preventDefault();
    }}
    placeholder={t(m.searchProgramsLabel)}
    aria-label={t(m.searchProgramsLabel)}
  />
  <div class="max-h-60 overflow-y-auto pe-1">
    <RegionState
      status={list.status}
      minHeight="6rem"
      errorMessage={t(
        failureMessage(list.failure, adminMessages.loadFailed).message,
      )}
      onRetry={() => void list.loadMore()}
      emptyTitle={asked ? t(m.assignNoMatches) : emptyText}
    >
      <ul id="{id}-list" class="grid grid-cols-1 gap-2">
        {#each list.items as program (program.id)}
          <li>
            <button
              type="button"
              class="focus-ring flex min-h-11 w-full flex-wrap items-center gap-2 rounded-tile border border-rim p-3 text-start {program.id ===
              selectedId
                ? 'bg-accent-fill/15'
                : 'bg-surface-solid/50 hover:bg-surface-solid/80'}"
              aria-pressed={selectedId === undefined
                ? undefined
                : program.id === selectedId}
              onclick={() => onPick(program)}
            >
              <span class="min-w-0 flex-1 font-medium break-words">
                {program.title}
              </span>
            </button>
          </li>
        {/each}
      </ul>
      <div class="pt-2">
        <LoadMore {list} name={t(m.programsHeading)} automatic />
      </div>
    </RegionState>
  </div>
</div>
