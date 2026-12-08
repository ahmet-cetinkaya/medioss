<!--
  @component
  Today's article inside the daily-suggestion card: the same article for
  everyone all day, shown as a content card that opens the article. It loads
  on its own, with its own error and Retry (FR-029), and shows an empty
  state when the host has added no articles.

  Props: `headingLevel` (level of the card title and the empty-state title).
-->
<script lang="ts">
  import { onMount } from "svelte";
  import {
    coverUrl,
    fetchDailyArticle,
    type ArticleSummary,
  } from "$lib/api/articles";
  import { type ServerReason } from "$lib/api/server-reason";
  import { failureMessage, reasonOf } from "$lib/api/failure";
  import ContentCard from "$lib/components/content/content-card.svelte";
  import RegionState from "$lib/components/feedback/region-state.svelte";
  import { t } from "$lib/i18n/locale.svelte";
  import { ROUTES } from "$lib/navigation/routes";
  import { homeMessages as m } from "./home.messages";

  type Props = { headingLevel: 3 | 4 };

  let { headingLevel }: Props = $props();

  // `undefined` while loading; `null` when there are no articles.
  let article = $state<ArticleSummary | null | undefined>(undefined);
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

  async function load() {
    const id = ++request;
    article = undefined;
    failure = null;
    try {
      const result = await fetchDailyArticle();
      if (id === request) article = result;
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
    <ContentCard
      href={`${ROUTES.articles.path}${article.id}/`}
      title={article.title}
      coverUrl={coverUrl(article)}
      artworkSeed={article.id}
      artworkCategory="library"
      aspect="3/2"
      {headingLevel}
    />
  {/if}
</RegionState>
