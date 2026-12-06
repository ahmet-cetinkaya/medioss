<script lang="ts">
  import { Select as SelectPrimitive } from "bits-ui";
  import AppIcon from "$lib/components/icons/app-icon.svelte";
  import { cn, type WithoutChild } from "$lib/utils.js";

  let {
    ref = $bindable(null),
    class: className,
    value,
    label,
    children: childrenProp,
    ...restProps
  }: WithoutChild<SelectPrimitive.ItemProps> = $props();
</script>

<SelectPrimitive.Item
  bind:ref
  {value}
  {label}
  data-slot="select-item"
  class={cn(
    "relative flex min-h-11 w-full cursor-default items-center gap-2 rounded-md py-2 ps-3 pe-9 text-sm text-ink-strong outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 data-highlighted:bg-accent-fill/15",
    className,
  )}
  {...restProps}
>
  {#snippet children({ selected, highlighted })}
    <span class="min-w-0 flex-1 break-words">
      {#if childrenProp}
        {@render childrenProp({ selected, highlighted })}
      {:else}
        {label || value}
      {/if}
    </span>
    {#if selected}
      <AppIcon
        name="check"
        size={20}
        class="pointer-events-none absolute end-3 text-accent-strong"
      />
    {/if}
  {/snippet}
</SelectPrimitive.Item>
