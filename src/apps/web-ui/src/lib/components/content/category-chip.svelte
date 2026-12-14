<!--
  @component
  A category name as a small chip. The default tint (a soft accent with strong
  accent text) is for solid white surfaces such as cards and the suggestion
  pill; on a glass panel pass a solid background in `class`. The chip is plain
  text with a screen-reader-only prefix ("Category") so its meaning is not
  lost when the visual cue is.

  Props: `name` (user content), `label` (translated "Category"), `class`.
-->
<script lang="ts">
  import { cn } from "$lib/utils.js";

  type Props = { name: string; label: string; class?: string };

  let { name, label, class: className }: Props = $props();
</script>

<span
  class={cn(
    "inline-flex w-fit max-w-full rounded-full bg-accent-soft px-3 py-0.5 text-sm font-medium break-words text-accent-strong",
    className,
  )}
>
  <span class="sr-only">{`${label}: `}</span>{name}
</span>
