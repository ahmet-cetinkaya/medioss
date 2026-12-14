<!--
  @component
  Articles reading surface: the list at /articles/, grouped by category like
  the Library, with medium cards (cover, title, short excerpt) in a wrapping grid (no
  sideways scroll), and one article at
  /articles/<id>/. The search and the category dropdown live in the shell
  header (see ArticlesPage); this shows the matching articles. Signed-in users
  only (the AppShell gate); admins author in Admin → Articles.
-->
<script lang="ts">
  import { onMount } from "svelte";
  import {
    coverUrl,
    fetchArticles,
    type ArticleSummary,
  } from "$lib/api/articles";
  import { failureMessage, reasonOf } from "$lib/api/failure";
  import type { ServerReason } from "$lib/api/server-reason";
  import RegionState from "$lib/components/feedback/region-state.svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import { t } from "$lib/i18n/translate";
  import ArticleCard from "./article-card.svelte";
  import { summaryText } from "$lib/articles/summary-text";
  import ArticleReader from "./article-reader.svelte";
  import { parseArticleId } from "./article-id";
  import {
    ALL_CATEGORIES,
    articlesBrowse as browse,
  } from "./articles-browse.svelte";
  import { articlesMessages as m } from "./articles.messages";
  import { groupArticles } from "./articles-groups";

  let articles = $state<ArticleSummary[] | null>(null);
  let failure = $state<ServerReason | null>(null);
  let latest = 0;

  onMount(() => browse.connect());

  async function load() {
    const ticket = ++latest;
    failure = null;
    try {
      const [, loaded] = await Promise.all([
        browse.loadCategories(),
        fetchArticles(
          browse.category === ALL_CATEGORIES
            ? undefined
            : Number(browse.category),
          browse.query || undefined,
          browse.favoritesOnly,
        ),
      ]);
      if (ticket !== latest) return;
      articles = loaded;
    } catch (error) {
      if (ticket === latest) failure = reasonOf(error);
    }
  }

  $effect(() => {
    void browse.category;
    void browse.query;
    void browse.favoritesOnly;
    if (browse.articleId === null) void load();
  });

  const status = $derived(
    failure
      ? "error"
      : articles === null
        ? "loading"
        : articles.length === 0
          ? "empty"
          : "ready",
  );
  const groups = $derived(groupArticles(articles ?? [], browse.categories));
  // The favorites view has its own empty message unless a search or a
  // category narrows it further.
  const noFavorites = $derived(browse.favoritesOnly && !browse.filtered);
  const errorMessage = $derived(
    t(failureMessage(failure, m.loadFailed).message),
  );

  // One handler for every card link: a plain click opens the article in
  // place; a modified click or a middle click keeps the browser's own
  // behavior (new tab, new window).
  function openFromList(event: MouseEvent) {
    if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey)
      return;
    const href = (event.target as Element).closest("a")?.getAttribute("href");
    const id = href ? parseArticleId(href) : null;
    if (id === null) return;
    event.preventDefault();
    browse.open(id);
  }
</script>

{#if browse.articleId !== null}
  <ArticleReader id={browse.articleId} onBack={browse.showList} />
{:else}
  <div class="flex flex-col gap-6">
    <RegionState
      {status}
      {errorMessage}
      onRetry={load}
      emptyTitle={t(
        noFavorites
          ? m.noFavoritesTitle
          : browse.filtered
            ? m.noMatchesTitle
            : m.noArticlesTitle,
      )}
      emptyText={t(
        noFavorites
          ? m.noFavoritesText
          : browse.filtered
            ? m.noMatchesText
            : m.noArticlesText,
      )}
    >
      {#snippet emptyAction()}
        {#if browse.filtered && !noFavorites}
          <Button variant="secondary" onclick={browse.clearFilters}>
            {t(m.clearFilters)}
          </Button>
        {/if}
      {/snippet}
      <div class="flex flex-col gap-8">
        {#each groups as group (group.key)}
          <section
            aria-labelledby="articles-group-{group.key}"
            class="flex flex-col gap-4"
          >
            <h2
              id="articles-group-{group.key}"
              class="text-heading break-words text-ink-strong"
            >
              {group.category?.name ?? t(m.uncategorized)}
            </h2>
            <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
            <ul class="flex flex-wrap gap-4" onclick={openFromList}>
              {#each group.articles as article (article.id)}
                <li class="w-full min-w-0 sm:w-64">
                  <ArticleCard
                    href="/articles/{article.id}/"
                    title={article.title}
                    description={summaryText(article)}
                    categoryName={group.category?.name ?? ""}
                    categoryLabel={t(m.categoryChipLabel)}
                    coverUrl={coverUrl(article)}
                    artworkSeed={article.id}
                    favorite={article.favorite}
                    favoriteLabel={t(m.favorite)}
                  />
                </li>
              {/each}
            </ul>
          </section>
        {/each}
      </div>
    </RegionState>
  </div>
{/if}
