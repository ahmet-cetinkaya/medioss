<!-- @component Add, rename and delete article-category dialogs; open them through the exported `ask*` functions. -->
<script lang="ts">
  import {
    createArticlesCategory,
    deleteArticlesCategory,
    renameArticlesCategory,
    type ArticleCategory,
  } from "$lib/api/articles";
  import ConfirmDialog from "$lib/components/dialogs/confirm-dialog.svelte";
  import FormDialog from "$lib/components/dialogs/form-dialog.svelte";
  import RenameDialog from "$lib/components/dialogs/rename-dialog.svelte";
  import { announce } from "$lib/components/feedback/announcer.svelte";
  import { Input } from "$lib/components/ui/input/index.js";
  import { Label } from "$lib/components/ui/label/index.js";
  import { t } from "$lib/i18n/translate";
  import { articlesAdminMessages as m } from "../articles/articles.messages";

  const CATEGORY_NAME_MAX_LENGTH = 80;

  let {
    id,
    onChanged,
    fallbackFocus,
  }: {
    id: string;
    onChanged: () => Promise<void>;
    fallbackFocus: () => HTMLElement | null;
  } = $props();

  let addOpen = $state(false);
  let newCategory = $state("");
  let target = $state<ArticleCategory | null>(null);
  let renameOpen = $state(false);
  let deleteOpen = $state(false);

  export function askAdd() {
    newCategory = "";
    addOpen = true;
  }
  export function askRename(category: ArticleCategory) {
    target = category;
    renameOpen = true;
  }
  export function askDelete(category: ArticleCategory) {
    target = category;
    deleteOpen = true;
  }

  async function runAdd() {
    const category = await createArticlesCategory(newCategory.trim());
    announce(t(m.categoryAdded, { name: category.name }));
    await onChanged();
  }
  async function runRename(name: string) {
    if (!target) return;
    await renameArticlesCategory(target.id, name);
    await onChanged();
  }
  async function runDelete() {
    const category = target;
    if (!category) return;
    await deleteArticlesCategory(category.id);
    announce(t(m.categoryDeleted, { name: category.name }));
    await onChanged();
  }
</script>

<FormDialog
  bind:open={addOpen}
  title={t(m.addCategoryTitle)}
  submitLabel={t(m.addCategory)}
  canSubmit={newCategory.trim() !== ""}
  onSubmit={runAdd}
>
  <div class="grid grid-cols-1 gap-2">
    <Label for="{id}-new-category">{t(m.categoryName)}</Label>
    <Input
      id="{id}-new-category"
      bind:value={newCategory}
      maxlength={CATEGORY_NAME_MAX_LENGTH}
      autocomplete="off"
      required
    />
  </div>
</FormDialog>

<RenameDialog
  bind:open={renameOpen}
  title={t(m.renameCategoryTitle)}
  currentName={target?.name ?? ""}
  onSave={runRename}
  maxlength={CATEGORY_NAME_MAX_LENGTH}
/>

<ConfirmDialog
  bind:open={deleteOpen}
  title={t(m.deleteCategoryTitle)}
  itemName={target?.name}
  consequence={t(m.deleteCategoryConsequence)}
  confirmLabel={t(m.deleteCategoryConfirm)}
  destructive
  onConfirm={runDelete}
  {fallbackFocus}
/>
