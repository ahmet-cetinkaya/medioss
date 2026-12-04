<!--
  @component
  Tag filter control for the Library screen (spec 0014 FR-002, FR-003, FR-012, FR-015).
  Renders a fieldset with a legend and checkboxes for offered tags. Hidden when no tags offered.
-->
<script lang="ts">
  import type { TagLabel } from "$lib/api/meditation-types";
  import { t } from "$lib/i18n/locale.svelte";
  import { libraryMessages as m } from "./library.messages";
  import { libraryQuery } from "$lib/library/library-query.svelte";

  let { tags }: { tags: readonly TagLabel[] } = $props();
</script>

{#if tags.length > 0}
  <fieldset class="flex flex-col gap-2">
    <legend class="text-sm font-medium text-ink-strong mb-1">
      {t(m.tagsLegend)}
    </legend>
    <div class="flex flex-wrap gap-2">
      {#each tags as tag (tag.id)}
        <label
          class="focus-ring flex min-h-11 items-center gap-2 rounded-full border border-chip-outline bg-surface-solid px-3 py-2 text-sm text-ink-strong cursor-pointer hover:border-accent"
        >
          <input
            type="checkbox"
            checked={libraryQuery.tagIds.includes(tag.id)}
            onchange={() => libraryQuery.toggleTag(tag.id)}
            class="size-4 rounded border-ink-muted text-accent focus:ring-accent"
          />
          <span>{tag.name}</span>
        </label>
      {/each}
    </div>
  </fieldset>
{/if}
