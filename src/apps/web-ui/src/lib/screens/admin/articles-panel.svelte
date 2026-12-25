<!-- @component Articles panel: category-grouped article cards with an overflow menu. -->
<script lang="ts">
  import { cardCoverUrl } from "$lib/api/card-cover";
  import { coverUrl, type ArticleSummary } from "$lib/api/articles";
  import ContentCard from "$lib/components/content/content-card.svelte";
  import AppIcon from "$lib/components/icons/app-icon.svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import OverflowItem from "$lib/components/ui/menu/overflow-item.svelte";
  import OverflowMenu from "$lib/components/ui/menu/overflow-menu.svelte";
  import { Panel } from "$lib/components/ui/panel/index.js";
  import { t } from "$lib/i18n/translate";
  import { articlesAdminMessages as m } from "../articles/articles.messages";
  import type { ArticleGroup } from "./articles-logic";

  let {
    id,
    groups,
    canAdd,
    hasAny,
    onAdd,
    onEdit,
    onDelete,
  }: {
    id: string;
    groups: ArticleGroup[];
    canAdd: boolean;
    hasAny: boolean;
    onAdd: () => void;
    onEdit: (article: ArticleSummary) => void;
    onDelete: (article: ArticleSummary) => void;
  } = $props();
</script>

<Panel aria-labelledby="{id}-articles-heading">
  {#snippet heading()}
    <div class="flex flex-wrap items-center justify-between gap-3">
      <h2 id="{id}-articles-heading" class="text-heading text-ink-strong">
        {t(m.articlesHeading)}
      </h2>
      <Button variant="secondary" disabled={!canAdd} onclick={onAdd}>
        <AppIcon name="plus" size={20} />
        {t(m.newArticle)}
      </Button>
    </div>
  {/snippet}
  {#if groups.length}
    <!-- Cards grouped by category like the admin Meditations panel; the
         overflow menu sits at the card's top-end corner. -->
    <div class="flex flex-col gap-6">
      {#each groups as group (group.category.id)}
        <section
          aria-labelledby="{id}-group-{group.category.id}"
          class="flex flex-col gap-3"
        >
          <h3
            id="{id}-group-{group.category.id}"
            class="font-medium text-ink-strong"
          >
            {group.category.name}
          </h3>
          <ul class="flex flex-wrap gap-4">
            {#each group.articles as article (article.id)}
              <li class="relative flex w-44 flex-col sm:w-48">
                <ContentCard
                  aspect="3/4"
                  headingLevel={4}
                  ariaLabel={t(m.editArticle, { title: article.title })}
                  onselect={() => onEdit(article)}
                  title={article.title}
                  coverUrl={cardCoverUrl(coverUrl(article))}
                  artworkSeed={article.id}
                  artworkCategory="library"
                />
                <div class="absolute end-0 top-0">
                  <OverflowMenu
                    label={t(m.articleActions, { title: article.title })}
                  >
                    <OverflowItem
                      label={t(m.editArticleItem)}
                      icon="pencil-simple"
                      onclick={() => onEdit(article)}
                    />
                    <OverflowItem
                      label={t(m.deleteArticle)}
                      icon="trash"
                      destructive
                      onclick={() => onDelete(article)}
                    />
                  </OverflowMenu>
                </div>
              </li>
            {/each}
          </ul>
        </section>
      {/each}
    </div>
  {:else}
    <p class="text-sm text-ink-muted">
      {t(hasAny ? m.noArticlesFiltered : m.noArticles)}
    </p>
  {/if}
</Panel>
