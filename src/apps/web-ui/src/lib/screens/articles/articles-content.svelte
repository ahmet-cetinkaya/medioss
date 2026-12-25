<!--
  @component
  Articles reading surface: the list at /articles/, grouped by category like
  the Library, with medium cards (cover, title, short excerpt). Each category
  is one row that scrolls sideways, with a "Show all" button that picks the
  category in the dropdown; a chosen category, a search or the favorites view
  lists the cards in a wrapping grid instead, and one article at
  /articles/<id>/. The search and the category dropdown live in the shell
  header (see ArticlesPage); this shows the matching articles. Signed-in users
  only (the AppShell gate); admins author in Admin → Articles.
-->
<script lang="ts">
  import { cardCoverUrl } from "$lib/api/card-cover";
  import { onMount, tick } from "svelte";
  import {
    coverUrl,
    fetchArticles,
    type ArticleSummary,
  } from "$lib/api/articles";
  import { failureMessage, reasonOf } from "$lib/api/failure";
  import type { ServerReason } from "$lib/api/server-reason";
  import RegionState from "$lib/components/feedback/region-state.svelte";
  import {
    cardRowClass,
    revealFocused,
  } from "$lib/components/content/card-row";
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
  // After "Show all" the pressed button is gone, so focus moves to the
  // heading of the category once its list has loaded.
  let focusHeadingAfterLoad = false;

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
      if (focusHeadingAfterLoad) {
        focusHeadingAfterLoad = false;
        await tick();
        document.querySelector<HTMLElement>("[id^='articles-group-']")?.focus();
      }
    } catch (error) {
      if (ticket !== latest) return;
      // A failed load must not leave the request for later: the next load
      // would pull focus out of whatever the reader is using.
      focusHeadingAfterLoad = false;
      failure = reasonOf(error);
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
  // Without a search, a category or the favorites view, each category is one
  // row that scrolls sideways and offers "Show all"; otherwise the articles
  // wrap down the page.
  const overview = $derived(!browse.filtered && !browse.favoritesOnly);
  // The favorites view has its own empty message unless a search or a
  // category narrows it further.
  const noFavorites = $derived(browse.favoritesOnly && !browse.filtered);
  const errorMessage = $derived(
    t(failureMessage(failure, m.loadFailed).message),
  );

  function showCategory(id: number) {
    focusHeadingAfterLoad = true;
    browse.category = String(id);
  }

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
          {@const category = group.category}
          <section
            aria-labelledby="articles-group-{group.key}"
            class="flex flex-col gap-4"
          >
            <div class="flex items-center justify-between gap-3">
              <h2
                id="articles-group-{group.key}"
                tabindex="-1"
                class="min-w-0 text-heading break-words text-ink-strong outline-none"
              >
                {group.category?.name ?? t(m.uncategorized)}
              </h2>
              {#if overview && category}
                <Button
                  variant="ghost"
                  size="sm"
                  class="shrink-0"
                  aria-label={t(m.showAllIn, { name: category.name })}
                  onclick={() => showCategory(category.id)}
                >
                  {t(m.showAll)}
                </Button>
              {/if}
            </div>
            <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
            <ul
              class={overview ? cardRowClass : "flex flex-wrap gap-4"}
              onclick={openFromList}
              onfocusin={overview ? revealFocused : undefined}
            >
              {#each group.articles as article (article.id)}
                <li
                  class={overview
                    ? "w-64 shrink-0 snap-start"
                    : "w-full min-w-0 sm:w-64"}
                >
                  <ArticleCard
                    href="/articles/{article.id}/"
                    title={article.title}
                    description={summaryText(article)}
                    categoryName={group.category?.name ?? ""}
                    categoryLabel={t(m.categoryChipLabel)}
                    coverUrl={cardCoverUrl(coverUrl(article))}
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
