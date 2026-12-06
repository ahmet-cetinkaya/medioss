<script lang="ts">
  import { Select as SelectPrimitive } from "bits-ui";
  import AppIcon from "$lib/components/icons/app-icon.svelte";
  import { cn, type WithoutChild } from "$lib/utils.js";

  let {
    ref = $bindable(null),
    class: className,
    children,
    ...restProps
  }: WithoutChild<SelectPrimitive.TriggerProps> = $props();
</script>

<SelectPrimitive.Trigger
  bind:ref
  data-slot="select-trigger"
  class={cn(
    "glass-control focus-ring flex h-12 w-full min-w-0 items-center justify-between gap-3 rounded-full ps-5 pe-4 text-start text-base text-ink-strong disabled:cursor-not-allowed disabled:opacity-50",
    className,
  )}
  {...restProps}
>
  {@render children?.()}
  <AppIcon name="caret-down" size={20} class="shrink-0 text-ink-muted" />
</SelectPrimitive.Trigger>
