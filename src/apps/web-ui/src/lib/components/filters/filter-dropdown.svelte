<!--
  @component
  One-row filter dropdown built on the shadcn-svelte Select (bits-ui), the
  project's dropdown. The trigger is the pill used across the header row;
  the options open in a popover list with full keyboard and screen reader
  support from bits-ui (arrows, type-ahead, Escape returns focus).

  Props: `options` ({ value, label }[] with translated labels), `bind:value`,
  `legend` (translated name; the trigger's accessible name), `class`.
-->
<script lang="ts" generics="T extends string">
  import * as Select from "$lib/components/ui/select/index.js";
  import { cn } from "$lib/utils.js";

  type Props = {
    options: readonly { value: T; label: string }[];
    value?: T;
    legend: string;
    class?: string;
  };

  let {
    options,
    value = $bindable(),
    legend,
    class: className,
  }: Props = $props();

  const selectedLabel = $derived(
    options.find((option) => option.value === value)?.label ?? "",
  );
</script>

<div class={cn("w-full sm:max-w-xs", className)}>
  <Select.Root type="single" bind:value items={[...options]}>
    <Select.Trigger aria-label={legend}>{selectedLabel}</Select.Trigger>
    <Select.Content>
      {#each options as option (option.value)}
        <Select.Item value={option.value} label={option.label} />
      {/each}
    </Select.Content>
  </Select.Root>
</div>
