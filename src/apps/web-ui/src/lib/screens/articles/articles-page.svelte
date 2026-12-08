<!-- Logic-free wrapper (plan D1): the shell gates sign-in and owns the header
     search; the category dropdown rides the header row next to it. Both show
     on the list only, not while one article is open. -->
<script lang="ts">
  import { detailTitle } from "$lib/components/shell/detail-title.svelte";
  import AppShell from "$lib/components/shell/app-shell.svelte";
  import { t } from "$lib/i18n/locale.svelte";
  import ArticlesContent from "./articles-content.svelte";
  import { SEARCH_MAX_LENGTH } from "./articles-address";
  import { articlesBrowse } from "./articles-browse.svelte";
  import ArticlesHeaderFilter from "./articles-header-filter.svelte";
  import { articlesMessages as m } from "./articles.messages";

  const listing = $derived(articlesBrowse.articleId === null);
  const search = $derived({
    source: articlesBrowse,
    label: t(m.searchLabel),
    maxLength: SEARCH_MAX_LENGTH,
  });
</script>

<!-- An open article's title is the in-content h1 and the document title; the
     shell drops its own h1 once the title is known (as the Player does). -->
<AppShell
  screen="articles"
  search={listing ? search : false}
  title={!listing && detailTitle.name ? null : undefined}
  documentTitle={listing ? undefined : detailTitle.name}
>
  {#snippet headerActions()}
    {#if listing}<ArticlesHeaderFilter />{/if}
  {/snippet}
  {#snippet children()}<ArticlesContent />{/snippet}
</AppShell>
