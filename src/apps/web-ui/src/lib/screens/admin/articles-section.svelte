<!--
  @component
  Admin → Articles: categories (add, rename, delete), the articles in the
  selected category, and the editor for a new or existing article.
-->
<script lang="ts">
  import {
    deleteArticle,
    fetchArticle,
    fetchArticleCategories,
    fetchArticles,
    type ArticleCategory,
    type ArticleDetail,
    type ArticleSummary,
  } from "$lib/api/articles";
  import { failureMessage, reasonOf } from "$lib/api/failure";
  import type { ServerReason } from "$lib/api/server-reason";
  import ConfirmDialog from "$lib/components/dialogs/confirm-dialog.svelte";
  import AppIcon from "$lib/components/icons/app-icon.svelte";
  import { announce } from "$lib/components/feedback/announcer.svelte";
  import RegionState from "$lib/components/feedback/region-state.svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import OverflowItem from "$lib/components/ui/menu/overflow-item.svelte";
  import OverflowMenu from "$lib/components/ui/menu/overflow-menu.svelte";
  import { Panel } from "$lib/components/ui/panel/index.js";
  import { actionMessages } from "$lib/i18n/common.messages";
  import { t } from "$lib/i18n/translate";
  import {
    articlesAdminMessages as m,
    articlesMessages as reading,
  } from "../articles/articles.messages";
  import ArticleCategoryDialogs from "./article-category-dialogs.svelte";
  import ArticleEditor from "./article-editor.svelte";

  const id = "articles-admin";

  let categories = $state<ArticleCategory[]>([]);
  let selectedId = $state<number | undefined>();
  let articles = $state<ArticleSummary[] | null>(null);
  let failure = $state<ServerReason | null>(null);
  // `undefined`: list view; `null`: new article; otherwise the one edited.
  let editing = $state<ArticleDetail | null | undefined>(undefined);
  let categoryDialogs: ReturnType<typeof ArticleCategoryDialogs>;
  let headingElement = $state<HTMLElement | null>(null);
  let deleteOpen = $state(false);
  let deleteTarget = $state<ArticleSummary | null>(null);

  async function load() {
    failure = null;
    try {
      categories = await fetchArticleCategories();
      if (!categories.some((c) => c.id === selectedId))
        selectedId = categories[0]?.id;
      articles =
        selectedId === undefined ? [] : await fetchArticles(selectedId);
    } catch (error) {
      failure = reasonOf(error);
    }
  }

  $effect(() => {
    void load();
  });

  async function select(categoryId: number) {
    selectedId = categoryId;
    await load();
  }

  async function edit(summary: ArticleSummary) {
    try {
      editing = await fetchArticle(summary.id);
    } catch (error) {
      failure = reasonOf(error);
    }
  }

  async function closeEditor() {
    editing = undefined;
    await load();
  }

  async function runDelete() {
    const target = deleteTarget;
    if (!target) return;
    await deleteArticle(target.id);
    announce(t(m.deleted));
    await load();
  }

  const status = $derived(failure ? "error" : articles ? "ready" : "loading");
  const errorMessage = $derived(
    t(failureMessage(failure, reading.loadFailed).message),
  );
</script>

{#if editing !== undefined}
  <Panel aria-labelledby="{id}-editor-heading">
    {#snippet heading()}
      <h2 id="{id}-editor-heading" class="text-heading text-ink-strong">
        {editing ? editing.title : t(m.newArticle)}
      </h2>
    {/snippet}
    <ArticleEditor
      article={editing}
      {categories}
      defaultCategoryId={selectedId}
      onDone={closeEditor}
    />
  </Panel>
{:else}
  <div class="grid grid-cols-1 gap-6 lg:grid-cols-5">
    <Panel class="lg:col-span-2" aria-labelledby="{id}-categories-heading">
      {#snippet heading()}
        <h2
          id="{id}-categories-heading"
          bind:this={headingElement}
          tabindex="-1"
          class="text-heading text-ink-strong outline-none"
        >
          {t(m.categoriesHeading)}
        </h2>
      {/snippet}
      {#if categories.length}
        <ul class="grid grid-cols-1 gap-2">
          {#each categories as category (category.id)}
            <li
              class="flex items-center gap-1 rounded-tile ps-1 pe-1 {category.id ===
              selectedId
                ? 'bg-panel-tint'
                : 'bg-surface-solid/50'}"
            >
              <button
                type="button"
                aria-label={t(m.selectCategory, { name: category.name })}
                aria-current={category.id === selectedId ? "true" : undefined}
                class="focus-ring min-h-11 min-w-0 flex-1 rounded-tile px-3 py-2 text-start font-medium break-words text-ink-strong"
                onclick={() => select(category.id)}
              >
                {category.name}
              </button>
              <OverflowMenu
                label={t(m.categoryActions, { name: category.name })}
              >
                <OverflowItem
                  label={t(actionMessages.rename)}
                  icon="pencil-simple"
                  onclick={() => categoryDialogs.askRename(category)}
                />
                <OverflowItem
                  label={t(actionMessages.delete)}
                  icon="trash"
                  destructive
                  onclick={() => categoryDialogs.askDelete(category)}
                />
              </OverflowMenu>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="text-sm text-ink-muted">{t(m.noCategories)}</p>
      {/if}
      <div class="mt-4">
        <Button variant="secondary" onclick={() => categoryDialogs.askAdd()}>
          <AppIcon name="plus" size={20} />
          {t(m.addCategory)}
        </Button>
      </div>
    </Panel>

    <Panel class="lg:col-span-3" aria-labelledby="{id}-articles-heading">
      {#snippet heading()}
        <h2 id="{id}-articles-heading" class="text-heading text-ink-strong">
          {t(m.articlesHeading)}
        </h2>
      {/snippet}
      <RegionState {status} {errorMessage} onRetry={load}>
        {#if articles?.length}
          <ul class="grid grid-cols-1 gap-2">
            {#each articles as article (article.id)}
              <li
                class="flex items-center gap-1 rounded-tile bg-surface-solid/50 ps-1 pe-1"
              >
                <button
                  type="button"
                  aria-label={t(m.editArticle, { title: article.title })}
                  class="focus-ring min-h-11 min-w-0 flex-1 rounded-tile px-3 py-2 text-start font-medium break-words text-ink-strong"
                  onclick={() => edit(article)}
                >
                  {article.title}
                </button>
                <Button
                  variant="secondary"
                  onclick={() => {
                    deleteTarget = article;
                    deleteOpen = true;
                  }}
                >
                  {t(m.deleteArticle)}
                </Button>
              </li>
            {/each}
          </ul>
        {:else}
          <p class="text-sm text-ink-muted">{t(m.noArticles)}</p>
        {/if}
      </RegionState>
      <div class="mt-4">
        <Button
          disabled={selectedId === undefined}
          onclick={() => (editing = null)}
        >
          <AppIcon name="plus" size={20} />
          {t(m.newArticle)}
        </Button>
      </div>
    </Panel>
  </div>
{/if}

<ArticleCategoryDialogs
  bind:this={categoryDialogs}
  {id}
  onChanged={load}
  fallbackFocus={() => headingElement}
/>

<ConfirmDialog
  bind:open={deleteOpen}
  title={t(m.deleteArticleTitle)}
  itemName={deleteTarget?.title}
  consequence={t(m.deleteArticleConsequence)}
  confirmLabel={t(m.deleteArticle)}
  destructive
  onConfirm={runDelete}
  fallbackFocus={() => headingElement}
/>
