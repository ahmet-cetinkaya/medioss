<!--
  @component
  One article in a glass panel of limited width, centered in the content area
  like the Settings sections, so lines stay readable on large screens: title
  (the page's h1), cover, and the body rendered from sanitized Markdown
  (renderArticleHtml; embeds resolve through the article's media index). A 404 shows not found, like Program and Player:
  Retry cannot bring back a removed article.
-->
<script lang="ts">
  import {
    articleMediaUrl,
    coverUrl,
    fetchArticle,
    fetchArticleCategories,
    favoriteArticle,
    unfavoriteArticle,
    type ArticleDetail,
  } from "$lib/api/articles";
  import { failureMessage, reasonOf } from "$lib/api/failure";
  import type { ServerReason } from "$lib/api/server-reason";
  import { renderArticleHtml } from "$lib/articles/render-article-html";
  import CategoryChip from "$lib/components/content/category-chip.svelte";
  import InlineMessage from "$lib/components/feedback/inline-message.svelte";
  import AppIcon from "$lib/components/icons/app-icon.svelte";
  import { publishDetailTitle } from "$lib/components/shell/detail-title.svelte";
  import RegionState from "$lib/components/feedback/region-state.svelte";
  import IconButton from "$lib/components/ui/icon-button/icon-button.svelte";
  import { toggleFavoriteOptimistically } from "$lib/meditation/favorite-toggle";
  import { Button } from "$lib/components/ui/button/index.js";
  import { Panel } from "$lib/components/ui/panel/index.js";
  import { t } from "$lib/i18n/translate";
  import { articlesMessages as m } from "./articles.messages";

  let { id, onBack }: { id: number; onBack: () => void } = $props();

  let article = $state<ArticleDetail | null>(null);
  let failure = $state<ServerReason | null>(null);
  let categoryName = $state("");
  let favorite = $state(false);
  let favoritePending = $state(false);
  let notice = $state<string | null>(null);

  async function toggleFavorite() {
    if (!article || favoritePending) return;
    const articleId = article.id;
    favoritePending = true;
    try {
      await toggleFavoriteOptimistically(
        favorite,
        (value) => (favorite = value),
        (next) =>
          next ? favoriteArticle(articleId) : unfavoriteArticle(articleId),
      );
      notice = null;
    } catch {
      notice = t(m.favoriteFailed);
    } finally {
      favoritePending = false;
    }
  }

  async function load() {
    failure = null;
    article = null;
    try {
      const loaded = await fetchArticle(id);
      categoryName =
        (await fetchArticleCategories()).find(
          (c) => c.id === loaded.category_id,
        )?.name ?? "";
      article = loaded;
      favorite = loaded.favorite;
      notice = null;
    } catch (error) {
      failure = reasonOf(error);
    }
  }

  $effect(() => {
    void id;
    void load();
  });

  $effect(() => publishDetailTitle(article?.title));

  const status = $derived(
    failure === "notFound"
      ? "empty"
      : failure
        ? "error"
        : article
          ? "ready"
          : "loading",
  );
  const errorMessage = $derived(
    t(failureMessage(failure, m.articleLoadFailed).message),
  );
  const html = $derived(
    article
      ? renderArticleHtml(article.body, {
          window,
          media: article.media,
          mediaUrl: articleMediaUrl,
          missingMediaLabel: t(m.missingMedia),
        })
      : "",
  );
</script>

<div class="flex flex-col gap-6">
  <RegionState
    {status}
    {errorMessage}
    onRetry={load}
    headingLevel={2}
    emptyTitle={t(m.articleNotFoundTitle)}
    emptyText={t(m.articleNotFoundText)}
  >
    {#snippet emptyAction()}
      <Button variant="secondary" onclick={onBack}>
        {t(m.backToArticles)}
      </Button>
    {/snippet}
    {#if article}
      <!-- The shell's scroll area has no other focus stop in the article, so
           the article takes one: a keyboard user can then scroll it. -->
      <Panel
        as="article"
        aria-labelledby="article-heading"
        tabindex={0}
        class="focus-ring mx-auto w-full max-w-3xl"
      >
        <div class="flex w-full flex-col gap-4">
          <Button variant="ghost" onclick={onBack} class="self-start md:hidden">
            <AppIcon name="arrow-left" />
            {t(m.backToArticles)}
          </Button>
          <div class="flex items-start justify-between gap-3">
            <h1
              id="article-heading"
              class="text-title-lg text-ink-strong break-words"
            >
              {article.title}
            </h1>
            <IconButton
              icon="heart"
              filled={favorite}
              pressed={favorite}
              label={t(m.favorite)}
              onclick={() => void toggleFavorite()}
            />
          </div>
          {#if categoryName}
            <CategoryChip
              name={categoryName}
              label={t(m.categoryChipLabel)}
              class="border border-chip-outline bg-surface-solid font-normal text-ink-strong"
            />
          {/if}
          {#if article.description}
            <p
              class="text-body-lg break-words whitespace-pre-line text-ink-body"
            >
              {article.description}
            </p>
          {/if}
          {#if coverUrl(article)}
            <img
              src={coverUrl(article)}
              alt={t(m.coverAlt)}
              class="w-full rounded-panel"
            />
          {/if}
          {#if notice}
            <InlineMessage tone="error" role="status">{notice}</InlineMessage>
          {/if}
          {#if article.broken_media_ids.length}
            <InlineMessage>{t(m.brokenMediaNotice)}</InlineMessage>
          {/if}
          <!-- Sanitized by renderArticleHtml (DOMPurify allowlist). -->
          <div class="article-body">{@html html}</div>
        </div>
      </Panel>
    {/if}
  </RegionState>
</div>
