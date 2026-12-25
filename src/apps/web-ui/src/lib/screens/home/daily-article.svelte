<!--
  @component
  Today's article inside the daily-suggestion card: the same article for
  everyone all day, shown as a pill (like the meditation pick) that opens the
  article. It loads
  on its own, with its own error and Retry (FR-029), and shows an empty
  state when the host has added no articles.

  Props: `headingLevel` (level of the empty-state title).
-->
<script lang="ts">
  import { cardCoverUrl } from "$lib/api/card-cover";
  import { onMount } from "svelte";
  import {
    coverUrl,
    fetchArticleCategories,
    fetchDailyArticle,
    type ArticleSummary,
  } from "$lib/api/articles";
  import { type ServerReason } from "$lib/api/server-reason";
  import { failureMessage, reasonOf } from "$lib/api/failure";
  import { contentMessages } from "$lib/components/content/content.messages";
  import NowPlayingPill from "$lib/components/content/now-playing-pill.svelte";
  import RegionState from "$lib/components/feedback/region-state.svelte";
  import { t } from "$lib/i18n/locale.svelte";
  import { ROUTES } from "$lib/navigation/routes";
  import { summaryText } from "$lib/articles/summary-text";
  import { homeMessages as m } from "./home.messages";

  type Props = { headingLevel: 3 | 4 };

  let { headingLevel }: Props = $props();

  // `undefined` while loading; `null` when there are no articles.
  let article = $state<ArticleSummary | null | undefined>(undefined);
  let categoryName = $state("");
  let failure = $state<ServerReason | null>(null);
  let request = 0;

  const status = $derived(
    failure
      ? "error"
      : article === undefined
        ? "loading"
        : article
          ? "ready"
          : "empty",
  );

  async function loadCategoryName(categoryId: number, id: number) {
    try {
      const name = (await fetchArticleCategories()).find(
        (category) => category.id === categoryId,
      )?.name;
      if (id === request) categoryName = name ?? "";
    } catch {
      // The chip is secondary: the pill works without it.
    }
  }

  async function load() {
    const id = ++request;
    article = undefined;
    categoryName = "";
    failure = null;
    try {
      const result = await fetchDailyArticle();
      if (id === request) article = result;
      if (result) void loadCategoryName(result.category_id, id);
    } catch (error) {
      if (id === request) failure = reasonOf(error);
    }
  }

  onMount(() => {
    void load();
  });
</script>

<RegionState
  {status}
  minHeight="8rem"
  {headingLevel}
  errorMessage={failure
    ? t(failureMessage(failure, m.articleFailed).message)
    : undefined}
  onRetry={() => void load()}
  emptyTitle={t(m.articleEmptyTitle)}
  emptyText={t(m.articleEmptyText)}
>
  {#if article}
    <NowPlayingPill
      glyph="article"
      title={article.title}
      description={summaryText(article)}
      badge={categoryName}
      badgeLabel={t(contentMessages.category)}
      href={`${ROUTES.articles.path}${article.id}/`}
      thumbnailUrl={cardCoverUrl(coverUrl(article))}
      artworkSeed={article.id}
      artworkCategory="library"
      playLabel={t(contentMessages.open, { title: article.title })}
    />
  {/if}
</RegionState>
