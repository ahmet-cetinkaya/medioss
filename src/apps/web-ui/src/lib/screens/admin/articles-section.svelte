<!--
  @component
  Admin → Articles: category-grouped article cards on the left, categories
  (filter, add, rename, delete) on the right, and the editor for a new or
  existing article.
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
  import { announce } from "$lib/components/feedback/announcer.svelte";
  import RegionState from "$lib/components/feedback/region-state.svelte";
  import { Panel } from "$lib/components/ui/panel/index.js";
  import { t } from "$lib/i18n/translate";
  import {
    articlesAdminMessages as m,
    articlesMessages as reading,
  } from "../articles/articles.messages";
  import ArticleCategoryDialogs from "./article-category-dialogs.svelte";
  import CategoriesPanel from "./article-categories-panel.svelte";
  import ArticleEditor from "./article-editor.svelte";
  import { groupArticles, type ArticleCategoryFilter } from "./articles-logic";
  import ArticlesPanel from "./articles-panel.svelte";

  const id = "articles-admin";

  let categories = $state<ArticleCategory[]>([]);
  let filter = $state<ArticleCategoryFilter>("all");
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
      if (filter !== "all" && !categories.some((c) => c.id === filter))
        filter = "all";
      articles = await fetchArticles();
    } catch (error) {
      failure = reasonOf(error);
    }
  }

  $effect(() => {
    void load();
  });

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

  // A new article starts in the filtered category, else in the first one.
  const defaultCategoryId = $derived(
    filter === "all" ? categories[0]?.id : filter,
  );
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
      {defaultCategoryId}
      onDone={closeEditor}
    />
  </Panel>
{:else}
  <RegionState {status} {errorMessage} onRetry={load}>
    <div
      class="grid grid-cols-1 gap-6 lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)] lg:items-start"
    >
      <ArticlesPanel
        {id}
        groups={groupArticles(articles ?? [], categories, filter)}
        canAdd={categories.length > 0}
        hasAny={(articles?.length ?? 0) > 0}
        onAdd={() => (editing = null)}
        onEdit={(article) => void edit(article)}
        onDelete={(article) => {
          deleteTarget = article;
          deleteOpen = true;
        }}
      />
      <CategoriesPanel
        {id}
        {categories}
        bind:filter
        bind:headingElement
        onAdd={() => categoryDialogs.askAdd()}
        onRename={(category) => categoryDialogs.askRename(category)}
        onDelete={(category) => categoryDialogs.askDelete(category)}
      />
    </div>
  </RegionState>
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
