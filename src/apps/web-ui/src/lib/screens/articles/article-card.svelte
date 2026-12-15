<!--
  @component
  One article in the Articles list: a medium card with the cover on top (or
  generated artwork when there is none) and a white part below with the title
  and the article's description under it. The category is a chip on the cover's
  bottom left. The whole card is one link named by the title; the chip and the
  description are its description.

  Props: `href`, `title`, `description` (plain text, may be empty),
  `categoryName` (empty for no chip), `categoryLabel` (translated "Category"), `coverUrl`
  (undefined for none), `artworkSeed`, `favorite` and `favoriteLabel` (a heart
  at the cover's top right, spec 0016).
-->
<script lang="ts">
  import CategoryChip from "$lib/components/content/category-chip.svelte";
  import FavoriteBadge from "$lib/components/content/favorite-badge.svelte";
  import GeneratedArtwork from "$lib/components/content/generated-artwork.svelte";

  type Props = {
    href: string;
    title: string;
    description: string;
    categoryName?: string;
    categoryLabel?: string;
    coverUrl?: string | null;
    artworkSeed: number;
    favorite?: boolean;
    favoriteLabel?: string;
  };

  let {
    href,
    title,
    description,
    categoryName = "",
    categoryLabel = "",
    coverUrl,
    artworkSeed,
    favorite = false,
    favoriteLabel = "",
  }: Props = $props();

  const id = $props.id();

  // A broken cover falls back to artwork; a new URL gets a fresh try.
  let failedUrl = $state<string | null>(null);
  const showCover = $derived(Boolean(coverUrl) && coverUrl !== failedUrl);
</script>

<a
  {href}
  aria-labelledby="{id}-title"
  aria-describedby={[
    categoryName ? `${id}-category` : "",
    description ? `${id}-description` : "",
  ]
    .join(" ")
    .trim() || undefined}
  class="focus-ring elevation-1 flex h-full min-w-0 flex-col overflow-hidden rounded-panel bg-surface-solid"
>
  <span class="relative block aspect-video overflow-hidden">
    {#if showCover}
      <img
        src={coverUrl}
        alt=""
        loading="lazy"
        decoding="async"
        class="absolute inset-0 size-full object-cover"
        onerror={() => (failedUrl = coverUrl ?? null)}
      />
    {:else}
      <GeneratedArtwork seed={artworkSeed} category="library" />
    {/if}
    {#if categoryName}
      <span
        id="{id}-category"
        class="absolute bottom-3 left-3 max-w-[calc(100%-1.5rem)]"
      >
        <CategoryChip
          name={categoryName}
          label={categoryLabel}
          class="bg-surface-solid"
        />
      </span>
    {/if}
    {#if favorite}
      <FavoriteBadge
        label={favoriteLabel}
        class="absolute top-3 right-3 size-7"
      />
    {/if}
  </span>
  <span class="flex min-w-0 flex-col gap-1 p-4">
    <h3
      id="{id}-title"
      class="line-clamp-2 font-medium break-words text-ink-strong"
    >
      {title}
    </h3>
    {#if description}
      <span
        id="{id}-description"
        class="line-clamp-3 text-sm break-words text-ink-body"
      >
        {description}
      </span>
    {/if}
  </span>
</a>
