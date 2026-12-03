<!--
  @component
  One article: title, cover, and the body rendered from sanitized Markdown
  (renderArticleHtml; embeds resolve through the article's media index).
-->
<script lang="ts">
  import {
    articleMediaUrl,
    coverUrl,
    fetchArticle,
    fetchArticleCategories,
    type ArticleDetail,
  } from "$lib/api/articles";
  import { failureMessage, reasonOf } from "$lib/api/failure";
  import type { ServerReason } from "$lib/api/server-reason";
  import { renderArticleHtml } from "$lib/articles/render-article-html";
  import InlineMessage from "$lib/components/feedback/inline-message.svelte";
  import RegionState from "$lib/components/feedback/region-state.svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import { t } from "$lib/i18n/translate";
  import { articlesMessages as m } from "./articles.messages";

  let { id, onBack }: { id: number; onBack: () => void } = $props();

  let article = $state<ArticleDetail | null>(null);
  let failure = $state<ServerReason | null>(null);
  let categoryName = $state("");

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
    } catch (error) {
      failure = reasonOf(error);
    }
  }

  $effect(() => {
    void id;
    void load();
  });

  const status = $derived(failure ? "error" : article ? "ready" : "loading");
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
  <div>
    <Button variant="secondary" onclick={onBack}>{t(m.backToArticles)}</Button>
  </div>
  <RegionState {status} {errorMessage} onRetry={load}>
    {#if article}
      <article class="flex max-w-3xl flex-col gap-4">
        <h2 class="text-title-lg text-ink-strong break-words">
          {article.title}
        </h2>
        {#if categoryName}
          <p class="text-sm text-ink-muted">
            {t(m.categoryPrefix, { name: categoryName })}
          </p>
        {/if}
        {#if coverUrl(article)}
          <img
            src={coverUrl(article)}
            alt={t(m.coverAlt)}
            class="w-full rounded-panel"
          />
        {/if}
        {#if article.broken_media_ids.length}
          <InlineMessage>{t(m.brokenMediaNotice)}</InlineMessage>
        {/if}
        <!-- Sanitized by renderArticleHtml (DOMPurify allowlist). -->
        <div class="article-body">{@html html}</div>
      </article>
    {/if}
  </RegionState>
</div>
