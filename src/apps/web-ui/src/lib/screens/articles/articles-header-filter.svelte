<!--
  @component
  The Articles category dropdown for the shell header row, next to the search
  (one row on desktop). Shares `articlesBrowse` with ArticlesContent.
-->
<script lang="ts">
  import {
    fetchArticleCategories,
    type ArticleCategory,
  } from "$lib/api/articles";
  import FilterDropdown from "$lib/components/filters/filter-dropdown.svelte";
  import { t } from "$lib/i18n/locale.svelte";
  import { ALL_CATEGORIES, articlesBrowse } from "./articles-browse.svelte";
  import { articlesMessages as m } from "./articles.messages";

  let categories = $state<ArticleCategory[]>([]);

  // A failed load leaves only "All"; the list reports its own load error.
  $effect(() => {
    void fetchArticleCategories()
      .then((loaded) => (categories = loaded))
      .catch(() => (categories = []));
  });

  const options = $derived([
    { value: ALL_CATEGORIES, label: t(m.allCategories) },
    ...categories.map((c) => ({ value: String(c.id), label: c.name })),
  ]);
</script>

{#if categories.length}
  <FilterDropdown
    {options}
    bind:value={articlesBrowse.category}
    legend={t(m.categoryLegend)}
  />
{/if}
