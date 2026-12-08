<!-- Logic-free wrapper (plan D1): the shell gates, ProgramContent loads and
     lifts the program title into `detailTitle`. -->
<script lang="ts">
  import { detailTitle } from "$lib/components/shell/detail-title.svelte";
  import AppShell from "$lib/components/shell/app-shell.svelte";
  import ProgramContent from "./program-content.svelte";
</script>

<!-- Once the program is loaded its title is the in-content h1 and the
     document title; the shell drops its own h1 (as the Player does). -->
<AppShell
  screen="program"
  title={detailTitle.name ? null : undefined}
  documentTitle={detailTitle.name}
>
  {#snippet children()}<ProgramContent />{/snippet}
</AppShell>
