<!-- @component Tags panel: tag list with use count and create/rename/delete actions. -->
<script lang="ts">
  import type { AdminTag } from "$lib/api/meditation";
  import AppIcon from "$lib/components/icons/app-icon.svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import OverflowItem from "$lib/components/ui/menu/overflow-item.svelte";
  import OverflowMenu from "$lib/components/ui/menu/overflow-menu.svelte";
  import { Panel } from "$lib/components/ui/panel/index.js";
  import { t } from "$lib/i18n/locale.svelte";
  import { meditationAdminMessages as m } from "./admin.messages";

  let {
    id,
    tags,
    headingElement = $bindable(null),
    onAdd,
    onRename,
    onDelete,
  }: {
    id: string;
    tags: AdminTag[];
    headingElement: HTMLElement | null;
    onAdd: () => void;
    onRename: (tag: AdminTag) => void;
    onDelete: (tag: AdminTag) => void;
  } = $props();
</script>

<Panel aria-labelledby="{id}-tag-heading">
  {#snippet heading()}
    <div class="flex items-center justify-between gap-3">
      <h2
        id="{id}-tag-heading"
        bind:this={headingElement}
        tabindex="-1"
        class="text-heading text-ink-strong"
      >
        {t(m.tagsPanelHeading)}
      </h2>
      <Button variant="secondary" onclick={onAdd}>
        <AppIcon name="plus" size={20} />{t(m.addTag)}
      </Button>
    </div>
  {/snippet}
  {#if tags.length}
    <ul class="grid grid-cols-1 gap-2">
      {#each tags as tag (tag.id)}
        <li
          class="flex items-center gap-1 rounded-tile ps-1 pe-1 bg-surface-solid/50"
        >
          <div class="min-h-11 min-w-0 flex-1 px-3 py-2 text-start">
            <p class="font-medium break-words text-ink-strong">{tag.name}</p>
            <p class="text-sm text-ink-muted">
              {t(m.tagUsage, { count: tag.meditation_count })}
            </p>
          </div>
          <OverflowMenu label={t(m.tagActions, { name: tag.name })}>
            <OverflowItem
              label={t(m.renameTagItem)}
              icon="pencil-simple"
              onclick={() => onRename(tag)}
            />
            <OverflowItem
              label={t(m.deleteTagItem)}
              icon="trash"
              destructive
              onclick={() => onDelete(tag)}
            />
          </OverflowMenu>
        </li>
      {/each}
    </ul>
  {:else}
    <p class="text-sm text-ink-muted">{t(m.noTags)}</p>
  {/if}
</Panel>
