<!--
  @component
  The "Show articles" dropdown (All or Favorites). Shares `articlesBrowse`
  with ArticlesContent. On a phone the shell header row has no room for it
  beside the search and the category, so the page renders it in the content
  instead (`class` positions it).

  Props: `class`.
-->
<script lang="ts">
  import Dropdown from "$lib/components/dropdown.svelte";
  import { t } from "$lib/i18n/locale.svelte";
  import {
    SHOW_ALL,
    SHOW_FAVORITES,
    articlesBrowse,
  } from "./articles-browse.svelte";
  import { articlesMessages as m } from "./articles.messages";

  let { class: className }: { class?: string } = $props();

  const options = $derived([
    { value: SHOW_ALL, label: t(m.showAll) },
    { value: SHOW_FAVORITES, label: t(m.showFavorites) },
  ]);
</script>

<Dropdown
  {options}
  bind:value={articlesBrowse.show}
  legend={t(m.showLegend)}
  class={className}
/>
