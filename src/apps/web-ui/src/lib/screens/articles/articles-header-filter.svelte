<!--
  @component
  The Articles category dropdown for the shell header row, next to the
  search: "All", "Favorites" (the caller's favorite articles) and one choice
  per category. Shares `articlesBrowse` with ArticlesContent.
-->
<script lang="ts">
  import Dropdown from "$lib/components/dropdown.svelte";
  import { t } from "$lib/i18n/locale.svelte";
  import {
    ALL_CATEGORIES,
    FAVORITES_VIEW,
    articlesBrowse,
  } from "./articles-browse.svelte";
  import { articlesMessages as m } from "./articles.messages";

  // A failed load leaves "All" and "Favorites"; the list loads the
  // categories with the articles and shows the failure with its Retry button.
  $effect(() => {
    articlesBrowse.loadCategories().catch(() => {});
  });

  const options = $derived([
    { value: ALL_CATEGORIES, label: t(m.allCategories) },
    { value: FAVORITES_VIEW, label: t(m.showFavorites) },
    ...articlesBrowse.categories.map((c) => ({
      value: String(c.id),
      label: c.name,
    })),
  ]);
</script>

<Dropdown
  {options}
  bind:value={articlesBrowse.view}
  legend={t(m.categoryLegend)}
  class="md:w-56"
/>
