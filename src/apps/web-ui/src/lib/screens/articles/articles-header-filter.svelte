<!--
  @component
  The Articles category dropdown for the shell header row, next to the search
  (one row on desktop). Shares `articlesBrowse` with ArticlesContent.
-->
<script lang="ts">
  import FilterDropdown from "$lib/components/filters/filter-dropdown.svelte";
  import { t } from "$lib/i18n/locale.svelte";
  import { ALL_CATEGORIES, articlesBrowse } from "./articles-browse.svelte";
  import { articlesMessages as m } from "./articles.messages";

  // A failed load leaves only "All"; the list loads the categories with the
  // articles and shows the failure with its Retry button.
  $effect(() => {
    articlesBrowse.loadCategories().catch(() => {});
  });

  const options = $derived([
    { value: ALL_CATEGORIES, label: t(m.allCategories) },
    ...articlesBrowse.categories.map((c) => ({
      value: String(c.id),
      label: c.name,
    })),
  ]);
</script>

{#if articlesBrowse.categories.length}
  <FilterDropdown
    {options}
    bind:value={articlesBrowse.category}
    legend={t(m.categoryLegend)}
  />
{/if}
