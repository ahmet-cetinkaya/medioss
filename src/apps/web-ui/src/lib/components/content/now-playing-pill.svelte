<!--
  @component
  Now-playing / suggestion pill (DESIGN_SYSTEM §5.10). The whole pill is one
  clickable target: the image, title and meta sit inside the same link as
  the play control, so clicking anywhere opens the Player. `playLabel` is the
  link's accessible name (default "Play {title}"). `state="loading"` swaps
  the glyph for the busy ring.

  Props: `title` (user content), `href` (the Player address), `meta`
  (formatted parts, joined by an aria-hidden vertical divider), `description`
  (a short plain-text line under the title, cut after two lines; read as the
  link's description), `badge` (a small chip such as a category, on its own
  row under the description; `badgeLabel` is its screen-reader prefix),
  `thumbnailUrl` (decorative image), `artworkSeed` + `artworkCategory`
  (artwork when there is no image), `playLabel` (translated), `glyph`
  (icon of the round control: "play" for audio, "article" for a text link;
  default "play"), `state` ("idle" | "loading", default "idle"), `class`.
-->
<script lang="ts">
  import type { ArtworkCategory } from "$lib/artwork/artwork-palette";
  import AppIcon from "$lib/components/icons/app-icon.svelte";
  import CategoryChip from "./category-chip.svelte";
  import type { IconName } from "$lib/components/icons/icon-name";
  import { t } from "$lib/i18n/translate";
  import { cn } from "$lib/utils.js";
  import { contentMessages } from "./content.messages";
  import GeneratedArtwork from "./generated-artwork.svelte";

  type Props = {
    title: string;
    href: string;
    meta?: string[];
    description?: string;
    badge?: string;
    badgeLabel?: string;
    thumbnailUrl?: string | null;
    artworkSeed?: string | number;
    artworkCategory?: ArtworkCategory;
    playLabel?: string;
    glyph?: IconName;
    state?: "idle" | "loading";
    class?: string;
  };

  let {
    title,
    href,
    meta = [],
    description = "",
    badge = "",
    badgeLabel = "",
    thumbnailUrl = null,
    artworkSeed,
    artworkCategory = "meditation",
    playLabel,
    glyph = "play",
    state: pillState = "idle",
    class: className,
  }: Props = $props();

  const id = $props.id();
  let failedUrl = $state<string | null>(null);
  const showImage = $derived(
    Boolean(thumbnailUrl) && thumbnailUrl !== failedUrl,
  );
</script>

<a
  {href}
  aria-label={playLabel ?? t(contentMessages.play, { title })}
  aria-describedby={[
    description ? `${id}-description` : "",
    badge ? `${id}-badge` : "",
  ]
    .join(" ")
    .trim() || undefined}
  class={cn(
    "glass-solid focus-ring flex min-h-20 min-w-0 cursor-pointer items-center gap-3 rounded-full p-3 motion-safe:transition-colors motion-safe:duration-(--duration-fast) hover:text-accent-strong",
    className,
  )}
>
  <span
    aria-hidden="true"
    class="relative block size-14 shrink-0 overflow-hidden rounded-full"
  >
    {#if showImage}
      <img
        src={thumbnailUrl}
        alt=""
        decoding="async"
        class="absolute inset-0 size-full object-cover"
        onerror={() => (failedUrl = thumbnailUrl)}
      />
    {:else}
      <GeneratedArtwork
        seed={artworkSeed ?? title}
        category={artworkCategory}
      />
    {/if}
  </span>
  <span class="flex min-w-0 flex-1 flex-col gap-0.5">
    <span
      class="text-body-lg flex min-h-11 items-center font-semibold leading-tight break-words text-ink-strong"
    >
      {title}
    </span>
    {#if description}
      <span
        id="{id}-description"
        class="line-clamp-2 text-meta break-words text-ink-body"
      >
        {description}
      </span>
    {/if}
    {#if badge}
      <span id="{id}-badge" class="mt-0.5 flex min-w-0">
        <CategoryChip name={badge} label={badgeLabel} class="text-meta" />
      </span>
    {/if}
    {#if meta.length > 0}
      <span
        class="flex flex-wrap items-center gap-x-2 text-meta break-words text-ink-muted"
      >
        {#each meta as part, i (i)}
          {#if i > 0}
            <span aria-hidden="true" class="h-3 w-px bg-ink-faint"></span>
          {/if}
          <span class="min-w-0">{part}</span>
        {/each}
      </span>
    {/if}
  </span>
  <span
    aria-hidden="true"
    class={cn(
      "flex size-12 shrink-0 items-center justify-center rounded-full",
      pillState === "loading"
        ? "text-accent-strong"
        : "bg-accent-fill text-primary-foreground",
    )}
  >
    {#if pillState === "loading"}
      <span
        class="size-4 rounded-full border-2 border-current border-r-transparent motion-safe:animate-spin"
      ></span>
    {:else}
      <AppIcon name={glyph} filled />
    {/if}
  </span>
</a>
