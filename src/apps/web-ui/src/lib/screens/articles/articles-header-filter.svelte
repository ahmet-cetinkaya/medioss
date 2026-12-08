<!--
  @component
  The Articles dropdowns for the shell header row, next to the search (one
  row on desktop): the favorites view (All or Favorites) and the category.
  Shares `articlesBrowse` with ArticlesContent.
-->
<script lang="ts">
  import Dropdown from "$lib/components/dropdown.svelte";
  import { t } from "$lib/i18n/locale.svelte";
  import {
    ALL_CATEGORIES,
    SHOW_ALL,
    SHOW_FAVORITES,
    articlesBrowse,
  } from "./articles-browse.svelte";
  import { articlesMessages as m } from "./articles.messages";

  // A failed load leaves only "All"; the list loads the categories with the
  // articles and shows the failure with its Retry button.
  $effect(() => {
    articlesBrowse.loadCategories().catch(() => {});
  });

  const showOptions = $derived([
    { value: SHOW_ALL, label: t(m.showAll) },
    { value: SHOW_FAVORITES, label: t(m.showFavorites) },
  ]);

  const options = $derived([
    { value: ALL_CATEGORIES, label: t(m.allCategories) },
    ...articlesBrowse.categories.map((c) => ({
      value: String(c.id),
      label: c.name,
    })),
  ]);
</script>

<Dropdown
  options={showOptions}
  bind:value={articlesBrowse.show}
  legend={t(m.showLegend)}
/>
{#if articlesBrowse.categories.length}
  <Dropdown
    {options}
    bind:value={articlesBrowse.category}
    legend={t(m.categoryLegend)}
  />
{/if}
