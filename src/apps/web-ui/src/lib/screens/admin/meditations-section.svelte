<!--
  @component
  Admin Meditations section (PB-13, PB-16): a drill-down hierarchy. Left:
  categories (filter chips + add) and programs (add; each row selects it and
  has an overflow menu: set category, add existing meditation, upload audio).
  Right: the selected program's meditations with move up/down reordering
  (one place at a time: the server decides, then the list is read again) and per-meditation actions (play, edit
  description, download, remove from program). State is client-side only; on
  small screens the two panes stack and "Back to programs" returns to the list.
-->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import {
    fetchCategoryChoices,
    fetchProgram,
    moveMember,
    programMembersUrl,
    libraryUrl,
    programsUrl,
    fetchAdminTags,
    type Meditation,
    type Program,
    type AdminTag,
  } from "$lib/api/meditation";
  import { ApiError } from "$lib/api/api-error";
  import { type ServerReason } from "$lib/api/server-reason";
  import {
    failureMessage as formatFailureMessage,
    NETWORK_OR_SERVER_REASONS,
    reasonOf,
  } from "$lib/api/failure";
  import {
    describeFailure,
    type Failure,
  } from "$lib/components/dialogs/form-dialog.svelte";
  import RegionState from "$lib/components/feedback/region-state.svelte";
  import { t } from "$lib/i18n/locale.svelte";
  import { PagedList } from "$lib/list/paged-list.svelte";
  import { groupPrograms } from "$lib/screens/library/library-groups";
  import {
    adminMessages,
    meditationAdminMessages as m,
  } from "./admin.messages";
  import AddMeditationDialogs from "./add-meditation-dialogs.svelte";
  import CategoryDialogs from "./category-dialogs.svelte";
  import TagDialogs from "./tag-dialogs.svelte";
  import TagPickerDialog from "./tag-picker-dialog.svelte";
  import MemberDialogs from "./member-dialogs.svelte";
  import CategoriesPanel from "./meditations-categories-panel.svelte";
  import TagsPanel from "./meditations-tags-panel.svelte";
  import DetailPanel from "./meditations-detail-panel.svelte";
  import {
    parseProgramId,
    type CategoryFilter,
    type MeditationsData,
  } from "./meditations-logic";
  import ProgramsPanel from "./meditations-programs-panel.svelte";
  import { say } from "./meditations-say";
  import UnassignedPanel from "./meditations-unassigned-panel.svelte";
  import ProgramDialogs from "./program-dialogs.svelte";
  import UploadDialog from "./upload-dialog.svelte";

  const id = $props.id();

  let data = $state<MeditationsData | null>(null);
  let loadFailure = $state<ServerReason | null>(null);
  // Kept apart, so that a later success of `load` does not hide it.
  let selectedFailure = $state<ServerReason | null>(null);
  let request = 0;

  const failure = $derived(loadFailure ?? selectedFailure);
  const status = $derived(failure ? "error" : data ? "ready" : "loading");
  const loadErrorText = $derived(
    t(
      formatFailureMessage(failure, adminMessages.loadFailed, {
        specificReasons: NETWORK_OR_SERVER_REASONS,
      }).message,
    ),
  );

  async function load(reset = true) {
    const current = ++request;
    if (reset) {
      data = null;
      loadFailure = null;
    }
    try {
      const [choices, tags] = await Promise.all([
        fetchCategoryChoices(),
        fetchAdminTags(),
      ]);
      if (current !== request) return;
      data = { ...choices, tags };
      loadFailure = null;
    } catch (error) {
      if (current === request) loadFailure = reasonOf(error);
    }
  }

  // Selection: category filter ("all" | "none" | category id) and program.
  // The selected program lives in the address (/admin/meditations/<id>/),
  // so reload, Back and bookmarks land on the same view.
  let filter = $state<CategoryFilter>("all");
  let selectedId = $state<number | null>(parseProgramId(location.pathname));

  // The programs arrive in batches, in the grouped order of the panel.
  const programList = new PagedList<Program>({ action: "programs.load" });
  $effect(() => {
    const url = programsUrl({
      category: filter === "all" ? undefined : filter,
      order: "category",
    });
    savedProgram = null;
    untrack(() => void programList.start(url));
  });
  // Library-style grouping: the server's category order, Uncategorized last.
  const groupedPrograms = $derived(
    groupPrograms(programList.items, data?.categories ?? []),
  );
  const programCount = $derived(
    (data?.categories ?? []).reduce(
      (sum, category) => sum + category.program_count,
      data?.uncategorizedCount ?? 0,
    ),
  );

  // The open program is read by itself, so it opens wherever it is in the
  // list. An address of a program that is gone falls back to the list.
  let selected = $state<Program | null>(null);
  let selectedRequest = 0;

  async function loadSelected() {
    const programId = selectedId;
    const current = ++selectedRequest;
    selectedFailure = null;
    if (programId === null) {
      selected = null;
      return;
    }
    if (selected?.id !== programId) selected = null;
    try {
      const program = await fetchProgram(programId);
      if (current === selectedRequest) selected = program;
    } catch (error) {
      if (current !== selectedRequest) return;
      if (error instanceof ApiError && error.status === 404) leaveProgram();
      else selectedFailure = reasonOf(error);
    }
  }

  function leaveProgram() {
    selectedId = null;
    selected = null;
    history.replaceState(history.state, "", "/admin/meditations/");
  }

  async function open() {
    await Promise.all([load(), loadSelected()]);
    // A failed load keeps the link so the retry action can still open it.
    if (data && selectedId !== null) await loadMembers();
  }
  onMount(() => void open());

  function retry() {
    void open();
    void programList.reload();
    void unassigned.reload();
  }

  // Meditations that belong to no program, in batches.
  const unassigned = new PagedList<Meditation>({ action: "library.load" });
  onMount(() => void unassigned.start(libraryUrl({ unassigned: true })));

  const countIn = (categoryId: number | null) =>
    categoryId === null
      ? (data?.uncategorizedCount ?? 0)
      : (data?.categories.find((category) => category.id === categoryId)
          ?.program_count ?? 0);

  // Members of the selected program, in batches.
  const members = new PagedList<Meditation>({
    action: "program.members.load",
  });
  let detailHeading = $state<HTMLElement | null>(null);
  let programsHeading = $state<HTMLElement | null>(null);
  let categoriesHeading = $state<HTMLElement | null>(null);

  async function loadMembers() {
    if (selectedId !== null) await members.start(programMembersUrl(selectedId));
  }

  // Reload what a change touched, without shrinking the loaded part; also the
  // members when the changed program is open.
  async function refresh(programId?: number, further = 0) {
    addedMember = null;
    savedProgram = null;
    savedMeditation = null;
    await Promise.all([
      load(false),
      programList.reload(),
      unassigned.reload(),
      loadSelected(),
    ]);
    if (programId !== undefined && programId === selectedId)
      await members.reload(further);
  }

  // A new meditation goes to the end of its program, so it is named until its
  // batch loads (FR-034). One further is read in case the end was loaded.
  let addedMember = $state<Pick<Meditation, "id" | "name"> | null>(null);
  const addedMemberOutOfView = $derived(
    addedMember &&
      members.next !== null &&
      !members.items.some((item) => item.id === addedMember?.id)
      ? addedMember.name
      : null,
  );

  async function refreshAfterAdd(
    programId: number,
    meditation: Pick<Meditation, "id" | "name">,
  ) {
    await refresh(programId, 1);
    if (programId !== selectedId) return;
    addedMember = meditation;
    if (addedMemberOutOfView)
      say(m.savedMeditationOutOfView, { title: meditation.name });
  }

  // A saved program that is not in the loaded part is named until it loads
  // (FR-034).
  let savedProgram = $state<Pick<Program, "id" | "title"> | null>(null);
  const isLoaded = (programId: number) =>
    programList.items.some((program) => program.id === programId);
  const savedOutOfView = $derived(
    savedProgram && !isLoaded(savedProgram.id) ? savedProgram.title : null,
  );

  async function refreshAfterSave(program: Pick<Program, "id" | "title">) {
    await refresh(program.id);
    savedProgram = program;
    if (!isLoaded(program.id)) say(m.savedOutOfView, { title: program.title });
  }

  // The same for a renamed meditation without a program.
  let savedMeditation = $state<Pick<Meditation, "id" | "name"> | null>(null);
  const savedMeditationOutOfView = $derived(
    savedMeditation &&
      !unassigned.items.some((item) => item.id === savedMeditation?.id)
      ? savedMeditation.name
      : null,
  );

  async function refreshAfterRename(
    meditation: Pick<Meditation, "id" | "name">,
  ) {
    const wasUnassigned = unassigned.items.some(
      (item) => item.id === meditation.id,
    );
    await refresh(selectedId ?? undefined);
    if (!wasUnassigned) return;
    savedMeditation = meditation;
    if (savedMeditationOutOfView)
      say(m.savedMeditationOutOfView, { title: meditation.name });
  }

  async function selectProgram(program: Program) {
    selectedId = program.id;
    selected = program;
    reorderFailure = null;
    memberFailure = null;
    addedMember = null;
    history.pushState(history.state, "", `/admin/meditations/${program.id}/`);
    void loadMembers();
    await tick();
    detailHeading?.focus();
  }

  async function backToPrograms() {
    selectedId = null;
    selected = null;
    selectedFailure = null;
    selectedRequest++;
    history.pushState(history.state, "", "/admin/meditations/");
    await tick();
    programsHeading?.focus();
  }

  // Browser Back/Forward between the list and a program detail.
  $effect(() => {
    const onPop = () => {
      const next = parseProgramId(location.pathname);
      if (next === selectedId) return;
      selectedId = next;
      reorderFailure = null;
      memberFailure = null;
      addedMember = null;
      void loadSelected();
      if (next !== null) void loadMembers();
    };
    window.addEventListener("popstate", onPop);
    return () => window.removeEventListener("popstate", onPop);
  });

  // Reorder: one place at a time; the server says whether it still holds.
  let reordering = $state(false);
  let reorderFailure = $state<Failure | null>(null);
  // Failure of a member action; cleared on selection change.
  let memberFailure = $state<Failure | null>(null);

  function focusMovedRow(movedId: number, delta: -1 | 1) {
    const dir = delta < 0 ? "up" : "down";
    const other = delta < 0 ? "down" : "up";
    const row = document.getElementById(`${id}-row-${movedId}`);
    const button =
      row?.querySelector<HTMLButtonElement>(
        `[data-move="${dir}"]:not(:disabled)`,
      ) ??
      row?.querySelector<HTMLButtonElement>(
        `[data-move="${other}"]:not(:disabled)`,
      );
    // The row is gone when another admin removed the meditation.
    (button ?? detailHeading)?.focus();
  }

  async function move(index: number, delta: -1 | 1) {
    const programId = selectedId;
    const moved = members.items[index];
    if (programId === null || !moved || reordering) return;
    const neighbor = members.items[index + delta];
    reordering = true;
    reorderFailure = null;
    let done = false;
    try {
      await moveMember(
        programId,
        moved.id,
        delta < 0 ? "up" : "down",
        neighbor?.id ?? null,
      );
      done = true;
    } catch (error) {
      reorderFailure = describeFailure(error);
    }
    // Refused or not, the order is read again, one further than before: the
    // moved row may now stand past the loaded end.
    if (selectedId === programId) await members.reload(1);
    reordering = false;
    const stillOpen = selectedId === programId;
    if (done) {
      // Others may have added or removed meditations: the list read again says
      // where the moved one stands.
      const at = stillOpen
        ? members.items.findIndex((member) => member.id === moved.id)
        : -1;
      const position = (at < 0 ? index + delta : at) + 1;
      say(m.moved, { name: moved.name, position });
    }
    // Keep keyboard focus on the moved row's button (DOM moves can drop it).
    await tick();
    if (stillOpen) focusMovedRow(moved.id, delta);
  }

  let categoryDialogs = $state<ReturnType<typeof CategoryDialogs>>();
  let tagDialogs = $state<ReturnType<typeof TagDialogs>>();
  let tagPickerDialog = $state<ReturnType<typeof TagPickerDialog>>();
  let programDialogs = $state<ReturnType<typeof ProgramDialogs>>();
  let addMeditationDialogs = $state<ReturnType<typeof AddMeditationDialogs>>();
  let uploadDialog = $state<ReturnType<typeof UploadDialog>>();
  let memberDialogs = $state<ReturnType<typeof MemberDialogs>>();

  let tagHeading = $state<HTMLElement | null>(null);

  let coverVersions = $state<Record<number, number>>({});
  const coverVersion = (programId: number) => coverVersions[programId] ?? 0;
  const bumpCoverVersion = (programId: number) =>
    (coverVersions[programId] = coverVersion(programId) + 1);
</script>

<RegionState
  {status}
  minHeight="24rem"
  errorMessage={loadErrorText}
  onRetry={retry}
>
  {#if data}
    <div
      class="grid grid-cols-1 gap-6 lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)] lg:items-start"
    >
      <div class={selectedId !== null ? "hidden" : "block"}>
        <ProgramsPanel
          {id}
          list={programList}
          groups={groupedPrograms}
          hasAny={programCount > 0}
          {savedOutOfView}
          {selectedId}
          {coverVersion}
          bind:headingElement={programsHeading}
          onAdd={() => programDialogs?.askAdd()}
          onSelect={(program) => void selectProgram(program)}
          onEdit={(program) => programDialogs?.askEdit(program)}
          onAddMeditation={(program) =>
            void addMeditationDialogs?.askAdd(program)}
          onUpload={(program) => uploadDialog?.ask(program)}
          onDelete={(program) => programDialogs?.askDelete(program)}
        />
      </div>

      <div class={selectedId !== null ? "hidden" : "block"}>
        <CategoriesPanel
          {id}
          categories={data.categories}
          bind:filter
          {countIn}
          bind:headingElement={categoriesHeading}
          onAdd={() => categoryDialogs?.askAdd()}
          onRename={(category) => categoryDialogs?.askRename(category)}
          onDelete={(category) => categoryDialogs?.askDelete(category)}
        />
        <div class="mt-6">
          <TagsPanel
            {id}
            tags={data.tags}
            bind:headingElement={tagHeading}
            onAdd={() => tagDialogs?.askAdd()}
            onRename={(tag) => tagDialogs?.askRename(tag)}
            onDelete={(tag) => tagDialogs?.askDelete(tag)}
          />
        </div>
      </div>

      {#if selectedId === null && unassigned.status !== "empty"}
        <div class="lg:col-span-2">
          <UnassignedPanel
            {id}
            list={unassigned}
            savedOutOfView={savedMeditationOutOfView}
            onAssign={(meditation) =>
              addMeditationDialogs?.askAssign(meditation)}
            onEditDescription={(meditation) =>
              memberDialogs?.askEditDescription(meditation)}
            onRename={(meditation) => memberDialogs?.askRename(meditation)}
            onDelete={(meditation) => memberDialogs?.askDelete(meditation)}
            onManageTags={(meditation) => tagPickerDialog?.ask(meditation)}
          />
        </div>
      {/if}

      <div class="lg:col-span-2 {selectedId !== null ? 'block' : 'hidden'}">
        <DetailPanel
          {id}
          {selected}
          categories={data.categories}
          {members}
          addedOutOfView={addedMemberOutOfView}
          {reordering}
          {reorderFailure}
          {memberFailure}
          {coverVersion}
          bind:headingElement={detailHeading}
          onBack={() => void backToPrograms()}
          onEdit={(program) => programDialogs?.askEdit(program)}
          onUpload={(program) => uploadDialog?.ask(program)}
          onDelete={(program) => programDialogs?.askDelete(program)}
          onAddMeditation={(program) =>
            void addMeditationDialogs?.askAdd(program)}
          onRetryMembers={() => void members.loadMore()}
          onMove={(index, delta) => void move(index, delta)}
          onEditDescription={(meditation) =>
            memberDialogs?.askEditDescription(meditation)}
          onAssignToProgram={(meditation) =>
            addMeditationDialogs?.askAssign(meditation)}
          onRemove={(meditation) => memberDialogs?.askRemove(meditation)}
          onRename={(meditation) => memberDialogs?.askRename(meditation)}
          onDeleteMeditation={(meditation) =>
            memberDialogs?.askDelete(meditation)}
          onManageTags={(meditation) => tagPickerDialog?.ask(meditation)}
        />
      </div>
    </div>
  {/if}
</RegionState>

<CategoryDialogs
  bind:this={categoryDialogs}
  {id}
  onChanged={() => refresh()}
  onDeleting={(category) => {
    if (filter === category.id) filter = "all";
  }}
/>

<TagDialogs bind:this={tagDialogs} {id} onChanged={() => refresh()} />

<TagPickerDialog
  bind:this={tagPickerDialog}
  {id}
  allTags={data?.tags ?? []}
  onChanged={() => refresh(selectedId ?? undefined)}
/>

<ProgramDialogs
  bind:this={programDialogs}
  {id}
  categories={data?.categories ?? []}
  onChanged={refresh}
  onSaved={refreshAfterSave}
  onCoverReplaced={bumpCoverVersion}
  onDeleted={(program) => {
    if (selectedId === program.id) void backToPrograms();
  }}
/>

<AddMeditationDialogs
  bind:this={addMeditationDialogs}
  {id}
  onAdded={refreshAfterAdd}
/>

<UploadDialog bind:this={uploadDialog} {id} onUploaded={refreshAfterAdd} />

<MemberDialogs
  bind:this={memberDialogs}
  {id}
  {selectedId}
  onChanged={() => refresh(selectedId ?? undefined)}
  onRenamed={refreshAfterRename}
  fallbackFocus={() => (selectedId === null ? programsHeading : detailHeading)}
/>
