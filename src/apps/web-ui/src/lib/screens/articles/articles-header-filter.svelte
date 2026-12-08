<!--
  @component
  The Articles dropdowns for the shell header row, next to the search (one
  row on desktop): the favorites view (All or Favorites) and the category.
  On a phone only the category sits here; the favorites view moves into the
  page (ArticlesContent). Shares `articlesBrowse` with ArticlesContent.
-->
<script lang="ts">
  import Dropdown from "$lib/components/dropdown.svelte";
  import { t } from "$lib/i18n/locale.svelte";
  import { ALL_CATEGORIES, articlesBrowse } from "./articles-browse.svelte";
  import { articlesMessages as m } from "./articles.messages";
  import ArticlesShowFilter from "./articles-show-filter.svelte";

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

<div class="flex items-center gap-3">
  <ArticlesShowFilter class="max-md:hidden md:w-44" />
  {#if articlesBrowse.categories.length}
    <Dropdown
      {options}
      bind:value={articlesBrowse.category}
      legend={t(m.categoryLegend)}
      class="md:w-56"
    />
  {/if}
</div>
