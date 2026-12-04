<!-- @component Add, rename and delete tag dialogs; open them through the exported `ask*` functions. -->
<script lang="ts">
  import {
    createTag,
    deleteTag,
    renameTag,
    type AdminTag,
  } from "$lib/api/meditation";
  import ConfirmDialog from "$lib/components/dialogs/confirm-dialog.svelte";
  import FormDialog from "$lib/components/dialogs/form-dialog.svelte";
  import RenameDialog from "$lib/components/dialogs/rename-dialog.svelte";
  import { Input } from "$lib/components/ui/input/index.js";
  import { Label } from "$lib/components/ui/label/index.js";
  import { t } from "$lib/i18n/locale.svelte";
  import { meditationAdminMessages as m } from "./admin.messages";
  import { say } from "./meditations-say";

  let {
    id,
    onChanged,
  }: {
    id: string;
    onChanged: () => Promise<void>;
  } = $props();

  let addOpen = $state(false);
  let addName = $state("");

  export function askAdd() {
    addName = "";
    addOpen = true;
  }

  async function runAdd() {
    const tag = await createTag(addName.trim());
    say(m.tagCreated, { name: tag.name });
    await onChanged();
  }

  let renameOpen = $state(false);
  let renameTarget = $state<AdminTag | null>(null);

  export function askRename(tag: AdminTag) {
    renameTarget = tag;
    renameOpen = true;
  }

  async function runRename(name: string) {
    const tag = renameTarget;
    if (!tag) return;
    await renameTag(tag.id, name);
    say(m.tagRenamed, { name });
    await onChanged();
  }

  let deleteOpen = $state(false);
  let deleteTarget = $state<AdminTag | null>(null);

  export function askDelete(tag: AdminTag) {
    deleteTarget = tag;
    deleteOpen = true;
  }

  async function runDelete() {
    const tag = deleteTarget;
    if (!tag) return;
    await deleteTag(tag.id);
    say(m.tagDeleted, { name: tag.name });
    deleteTarget = null;
    await onChanged();
  }
</script>

<FormDialog
  bind:open={addOpen}
  title={t(m.addTagTitle)}
  submitLabel={t(m.addTag)}
  canSubmit={addName.trim() !== ""}
  onSubmit={runAdd}
>
  <div class="grid grid-cols-1 gap-2">
    <Label for="{id}-tag-name">{t(m.tagName)}</Label>
    <Input id="{id}-tag-name" bind:value={addName} required />
  </div>
</FormDialog>

<RenameDialog
  bind:open={renameOpen}
  title={t(m.renameTagTitle)}
  currentName={renameTarget?.name ?? ""}
  label={t(m.tagName)}
  onSave={runRename}
/>

<ConfirmDialog
  bind:open={deleteOpen}
  title={t(m.deleteTagDialogTitle)}
  itemName={deleteTarget?.name}
  consequence={t(m.deleteTagDialogText)}
  confirmLabel={t(m.deleteTagItem)}
  destructive
  onConfirm={runDelete}
/>
