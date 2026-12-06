<!-- @component Article categories panel: filter rows with a rename/delete overflow menu. -->
<script lang="ts">
  import type { ArticleCategory } from "$lib/api/articles";
  import AppIcon from "$lib/components/icons/app-icon.svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import OverflowItem from "$lib/components/ui/menu/overflow-item.svelte";
  import OverflowMenu from "$lib/components/ui/menu/overflow-menu.svelte";
  import { Panel } from "$lib/components/ui/panel/index.js";
  import { actionMessages } from "$lib/i18n/common.messages";
  import { t } from "$lib/i18n/translate";
  import { articlesAdminMessages as m } from "../articles/articles.messages";
  import type { ArticleCategoryFilter } from "./articles-logic";

  let {
    id,
    categories,
    filter = $bindable(),
    headingElement = $bindable(null),
    onAdd,
    onRename,
    onDelete,
  }: {
    id: string;
    categories: ArticleCategory[];
    filter: ArticleCategoryFilter;
    headingElement: HTMLElement | null;
    onAdd: () => void;
    onRename: (category: ArticleCategory) => void;
    onDelete: (category: ArticleCategory) => void;
  } = $props();
</script>

<Panel aria-labelledby="{id}-categories-heading">
  {#snippet heading()}
    <div class="flex flex-wrap items-center justify-between gap-x-3 gap-y-2">
      <h2
        id="{id}-categories-heading"
        bind:this={headingElement}
        tabindex="-1"
        class="text-heading text-ink-strong outline-none"
      >
        {t(m.categoriesHeading)}
      </h2>
      <Button variant="secondary" onclick={onAdd}>
        <AppIcon name="plus" size={20} />{t(m.addCategory)}
      </Button>
    </div>
  {/snippet}
  {#if categories.length}
    <ul class="grid grid-cols-1 gap-2">
      {#each categories as category (category.id)}
        <li
          class="flex items-center gap-1 rounded-tile ps-1 pe-1 {filter ===
          category.id
            ? 'bg-accent-fill/15'
            : 'bg-surface-solid/50'}"
        >
          <button
            type="button"
            class="focus-ring min-h-11 min-w-0 flex-1 rounded-tile px-3 py-2 text-start font-medium break-words {filter ===
            category.id
              ? 'text-accent-strong'
              : 'text-ink-strong'}"
            aria-pressed={filter === category.id}
            onclick={() =>
              (filter = filter === category.id ? "all" : category.id)}
          >
            {t(m.categoryFilterNamed, {
              name: category.name,
              count: category.article_count,
            })}
          </button>
          <OverflowMenu label={t(m.categoryActions, { name: category.name })}>
            <OverflowItem
              label={t(actionMessages.rename)}
              icon="pencil-simple"
              onclick={() => onRename(category)}
            />
            <OverflowItem
              label={t(actionMessages.delete)}
              icon="trash"
              destructive
              onclick={() => onDelete(category)}
            />
          </OverflowMenu>
        </li>
      {/each}
    </ul>
  {:else}
    <p class="text-sm text-ink-muted">{t(m.noCategories)}</p>
  {/if}
</Panel>
