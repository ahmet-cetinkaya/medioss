<!-- @component Add and edit program dialogs; open them through the exported `ask*` functions. -->
<script lang="ts">
  import {
    assignCategory,
    createProgram,
    deleteProgram,
    removeProgramCover,
    replaceProgramCover,
    updateProgram,
    type Category,
    type Program,
  } from "$lib/api/meditation";
  import ConfirmDialog from "$lib/components/dialogs/confirm-dialog.svelte";
  import { Checkbox } from "$lib/components/ui/checkbox/index.js";
  import Dropdown from "$lib/components/dropdown.svelte";
  import FormDialog from "$lib/components/dialogs/form-dialog.svelte";
  import { Input } from "$lib/components/ui/input/index.js";
  import { Label } from "$lib/components/ui/label/index.js";
  import { Textarea } from "$lib/components/ui/textarea/index.js";
  import { actionMessages } from "$lib/i18n/common.messages";
  import { t } from "$lib/i18n/locale.svelte";
  import { meditationAdminMessages as m } from "./admin.messages";
  import { say } from "./meditations-say";

  const COVER_ACCEPT = "image/png,image/jpeg,image/webp";

  let {
    id,
    categories,
    onChanged,
    onSaved,
    onCoverReplaced,
    onDeleted,
  }: {
    id: string;
    categories: Category[];
    /** Reload after a program was deleted. */
    onChanged: () => Promise<void>;
    /** Reload after a program was added or edited. */
    onSaved: (program: Pick<Program, "id" | "title">) => Promise<void>;
    onCoverReplaced: (programId: number) => void;
    /** Called once a program is deleted, so the screen can leave it. */
    onDeleted: (program: Program) => void;
  } = $props();

  let addOpen = $state(false);
  let addTitle = $state("");
  let addDescription = $state("");
  let addCover = $state<File | null>(null);

  export function askAdd() {
    addTitle = "";
    addDescription = "";
    addCover = null;
    addOpen = true;
  }

  async function runAdd() {
    const program = await createProgram(
      addTitle.trim(),
      addDescription.trim() || null,
      addCover,
    );
    say(m.programCreated, { title: program.title });
    await onSaved(program);
  }

  // Title, description, category, cover.
  let editOpen = $state(false);
  let editTarget = $state<Program | null>(null);
  let editTitle = $state("");
  let editDescription = $state("");
  // Not "": bits-ui reads an empty value as "nothing chosen" and shows the placeholder.
  const NO_CATEGORY = "none";
  let editCategory = $state(NO_CATEGORY);
  let editCover = $state<File | null>(null);
  let editRemoveCover = $state(false);

  export function askEdit(program: Program) {
    editTarget = program;
    editTitle = program.title;
    editDescription = program.description ?? "";
    editCategory =
      program.category_id === null ? NO_CATEGORY : String(program.category_id);
    editCover = null;
    editRemoveCover = false;
    editOpen = true;
  }

  async function runEdit() {
    const program = editTarget;
    if (!program || editTitle.trim() === "") return;
    await updateProgram(
      program.id,
      editTitle.trim(),
      editDescription.trim() || null,
    );
    const categoryId =
      editCategory === NO_CATEGORY ? null : Number(editCategory);
    if (categoryId !== program.category_id)
      await assignCategory(program.id, categoryId);
    if (editCover) {
      await replaceProgramCover(program.id, editCover);
      onCoverReplaced(program.id);
    } else if (editRemoveCover && program.has_cover) {
      await removeProgramCover(program.id);
      onCoverReplaced(program.id);
    }
    say(m.programSaved, { title: editTitle.trim() });
    await onSaved({ id: program.id, title: editTitle.trim() });
  }

  // Its meditations stay in the library.
  let deleteOpen = $state(false);
  let deleteTarget = $state<Program | null>(null);

  export function askDelete(program: Program) {
    deleteTarget = program;
    deleteOpen = true;
  }

  async function runDelete() {
    const program = deleteTarget;
    if (!program) return;
    await deleteProgram(program.id);
    say(m.programDeleted, { title: program.title });
    deleteTarget = null;
    onDeleted(program);
    await onChanged();
  }
</script>

<FormDialog
  bind:open={addOpen}
  title={t(m.addProgramTitle)}
  submitLabel={t(m.createProgram)}
  canSubmit={addTitle.trim() !== ""}
  onSubmit={runAdd}
>
  <div class="grid grid-cols-1 gap-2">
    <Label for="{id}-title">{t(m.title)}</Label>
    <Input id="{id}-title" bind:value={addTitle} required />
  </div>
  <div class="grid grid-cols-1 gap-2">
    <Label for="{id}-program-description">{t(m.description)}</Label>
    <Textarea id="{id}-program-description" bind:value={addDescription} />
  </div>
  <div class="grid grid-cols-1 gap-2">
    <Label for="{id}-cover">{t(m.cover)}</Label>
    <Input
      id="{id}-cover"
      type="file"
      accept={COVER_ACCEPT}
      aria-describedby="{id}-cover-hint"
      onchange={(event) => (addCover = event.currentTarget.files?.[0] ?? null)}
    />
    <p id="{id}-cover-hint" class="text-sm text-ink-muted">{t(m.coverHint)}</p>
  </div>
</FormDialog>

<FormDialog
  bind:open={editOpen}
  title={t(m.editProgramTitle)}
  description={editTarget?.title}
  submitLabel={t(actionMessages.save)}
  canSubmit={editTitle.trim() !== ""}
  onSubmit={runEdit}
>
  <div class="grid grid-cols-1 gap-2">
    <Label for="{id}-edit-title">{t(m.title)}</Label>
    <Input id="{id}-edit-title" bind:value={editTitle} required />
  </div>
  <div class="grid grid-cols-1 gap-2">
    <Label for="{id}-edit-program-description">{t(m.description)}</Label>
    <Textarea
      id="{id}-edit-program-description"
      bind:value={editDescription}
      rows={3}
    />
  </div>
  <div class="grid grid-cols-1 gap-2">
    <Label for="{id}-edit-category">{t(m.categoryHeading)}</Label>
    <Dropdown
      id="{id}-edit-category"
      options={[
        { value: NO_CATEGORY, label: t(m.uncategorized) },
        ...categories.map((category) => ({
          value: String(category.id),
          label: category.name,
        })),
      ]}
      bind:value={editCategory}
      class="sm:max-w-none"
    />
  </div>
  <div class="grid grid-cols-1 gap-2">
    <Label for="{id}-edit-cover">{t(m.cover)}</Label>
    <Input
      id="{id}-edit-cover"
      type="file"
      accept={COVER_ACCEPT}
      aria-describedby="{id}-edit-cover-hint"
      onchange={(event) => (editCover = event.currentTarget.files?.[0] ?? null)}
    />
    <p id="{id}-edit-cover-hint" class="text-sm text-ink-muted">
      {t(m.editProgramHint)}
    </p>
    {#if editTarget?.has_cover && !editCover}
      <Checkbox bind:checked={editRemoveCover} label={t(m.removeCover)} />
    {/if}
  </div>
</FormDialog>

<ConfirmDialog
  bind:open={deleteOpen}
  title={t(m.deleteProgramDialogTitle)}
  itemName={deleteTarget?.title}
  consequence={t(m.deleteProgramDialogText)}
  confirmLabel={t(m.deleteProgramItem)}
  destructive
  onConfirm={runDelete}
/>
