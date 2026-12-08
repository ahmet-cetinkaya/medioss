<!--
  @component
  The heart that marks a favorited item on a card or row (spec 0016): a small
  filled heart on a solid chip, the same chip the completed check uses. The
  icon is decorative (hidden from screen readers); `label` is rendered as
  screen-reader-only text ("Favorite") so the state is not lost.

  Props: `label` (localized text for screen readers), `class` (position and
  size, e.g. `absolute top-3 right-3 size-7`).
-->
<script lang="ts">
  import AppIcon from "$lib/components/icons/app-icon.svelte";
  import { cn } from "$lib/utils.js";

  type Props = { label: string; class?: string };

  let { label, class: className }: Props = $props();
</script>

<span
  class={cn(
    "flex items-center justify-center rounded-full bg-surface-solid text-accent-strong",
    className,
  )}
>
  <AppIcon name="heart" size={14} filled />
  <span class="sr-only">{label}</span>
</span>
