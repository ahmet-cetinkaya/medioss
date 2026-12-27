<!--
  @component
  One program as the Library shows it, in a row, a grid or the favorites.
-->
<script lang="ts">
  import { cardCoverUrl } from "$lib/api/card-cover";
  import { programCoverUrl, type Program } from "$lib/api/meditation";
  import ContentCard from "$lib/components/content/content-card.svelte";
  import { contentMessages } from "$lib/components/content/content.messages";
  import { locale, t } from "$lib/i18n/locale.svelte";
  import { programProgressLabel } from "$lib/meditation/progress-label";
  import { ROUTES } from "$lib/navigation/routes";

  let { program }: { program: Program } = $props();
</script>

<ContentCard
  aspect="3/4"
  overlay
  class="max-w-48"
  href={`${ROUTES.program.path}?id=${program.id}`}
  title={program.title}
  progress={program.progress}
  progressLabel={programProgressLabel(program.progress, locale.current) ??
    undefined}
  coverUrl={program.has_cover
    ? cardCoverUrl(programCoverUrl(program.id))
    : null}
  artworkSeed={program.id}
  artworkCategory="meditation"
  completed={program.progress >= 1}
  favorite={program.favorite}
  favoriteLabel={t(contentMessages.favorite)}
/>
