<!--
  @component
  Articles reading surface: the list (category chips + title search) at
  /articles/ and one article at /articles/<id>/. Signed-in users only (the
  AppShell gate); admins author in Admin → Articles.
-->
<script lang="ts">
  import {
    coverUrl,
    fetchArticleCategories,
    fetchArticles,
    type ArticleCategory,
    type ArticleSummary,
  } from "$lib/api/articles";
  import { failureMessage, reasonOf } from "$lib/api/failure";
  import type { ServerReason } from "$lib/api/server-reason";
  import RegionState from "$lib/components/feedback/region-state.svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import { ChipGroup } from "$lib/components/ui/chip-group/index.js";
  import { Input } from "$lib/components/ui/input/index.js";
  import { Label } from "$lib/components/ui/label/index.js";
  import { t } from "$lib/i18n/translate";
  import { parseArticleId } from "./article-id";
  import ArticleReader from "./article-reader.svelte";
  import { articlesMessages as m } from "./articles.messages";

  const ALL = "all";

  let articleId = $state(parseArticleId(location.pathname));
  let categories = $state<ArticleCategory[]>([]);
  let articles = $state<ArticleSummary[] | null>(null);
  let failure = $state<ServerReason | null>(null);
  let category = $state<string>(ALL);
  let search = $state("");
  let latest = 0;

  $effect(() => {
    const onPop = () => (articleId = parseArticleId(location.pathname));
    window.addEventListener("popstate", onPop);
    return () => window.removeEventListener("popstate", onPop);
  });

  async function load() {
    const ticket = ++latest;
    failure = null;
    try {
      const [loadedCategories, loaded] = await Promise.all([
        fetchArticleCategories(),
        fetchArticles(
          category === ALL ? undefined : Number(category),
          search.trim() || undefined,
        ),
      ]);
      if (ticket !== latest) return;
      categories = loadedCategories;
      articles = loaded;
    } catch (error) {
      if (ticket === latest) failure = reasonOf(error);
    }
  }

  $effect(() => {
    void category;
    void search;
    if (articleId === null) void load();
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
  const options = $derived([
    { value: ALL, label: t(m.allCategories) },
    ...categories.map((c) => ({ value: String(c.id), label: c.name })),
  ]);
  const categoryName = (id: number) =>
    categories.find((c) => c.id === id)?.name ?? "";
  const isFiltered = $derived(category !== ALL || search.trim() !== "");
  function clearFilters() {
    category = ALL;
    search = "";
  }
  const errorMessage = $derived(
    t(failureMessage(failure, m.loadFailed).message),
  );

  function open(event: MouseEvent, id: number) {
    event.preventDefault();
    history.pushState(null, "", `/articles/${id}/`);
    articleId = id;
  }

  function backToList() {
    history.pushState(null, "", "/articles/");
    articleId = null;
  }
</script>

{#if articleId !== null}
  <ArticleReader id={articleId} onBack={backToList} />
{:else}
  <div class="flex flex-col gap-6">
    <div class="grid grid-cols-1 gap-2">
      <Label for="articles-search">{t(m.searchLabel)}</Label>
      <Input
        id="articles-search"
        type="search"
        bind:value={search}
        maxlength={200}
        autocomplete="off"
      />
    </div>
    {#if categories.length}
      <ChipGroup
        {options}
        bind:value={category}
        name="articles-category"
        legend={t(m.categoryLegend)}
        legendHidden
        showCheck={false}
      />
    {/if}
    <RegionState
      {status}
      {errorMessage}
      onRetry={load}
      emptyTitle={t(isFiltered ? m.noMatchesTitle : m.noArticlesTitle)}
      emptyText={t(isFiltered ? m.noMatchesText : m.noArticlesText)}
    >
      {#snippet emptyAction()}
        {#if isFiltered}
          <Button variant="secondary" onclick={clearFilters}>
            {t(m.clearFilters)}
          </Button>
        {/if}
      {/snippet}
      <ul class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
        {#each articles ?? [] as article (article.id)}
          <li class="overflow-hidden rounded-panel bg-surface-solid/50">
            <a
              href="/articles/{article.id}/"
              class="focus-ring flex h-full flex-col"
              onclick={(event) => open(event, article.id)}
            >
              {#if coverUrl(article)}
                <img
                  src={coverUrl(article)}
                  alt=""
                  loading="lazy"
                  class="aspect-video w-full object-cover"
                />
              {/if}
              <span class="flex flex-col gap-1 p-4">
                <span class="font-medium break-words text-ink-strong"
                  >{article.title}</span
                >
                <span class="text-sm text-ink-muted"
                  >{categoryName(article.category_id)}</span
                >
              </span>
            </a>
          </li>
        {/each}
      </ul>
    </RegionState>
  </div>
{/if}
