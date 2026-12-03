<!-- Logic-free wrapper (plan D1): the shell gates sign-in, ArticlesContent loads. -->
<script lang="ts">
  import AppShell from "$lib/components/shell/app-shell.svelte";
  import ArticlesContent from "./articles-content.svelte";
</script>

<AppShell screen="articles">
  {#snippet children()}<ArticlesContent />{/snippet}
</AppShell>
