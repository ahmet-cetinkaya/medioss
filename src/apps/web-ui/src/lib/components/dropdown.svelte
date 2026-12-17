<!--
  @component
  The project's dropdown, built on the shadcn-svelte Select (bits-ui). Use it
  for every single-choice list: a filter in a header row or a field in a form.
  The trigger is the glass pill (DESIGN_SYSTEM §5.14); the options open in a
  popover list with full keyboard and screen reader support from bits-ui
  (arrows, type-ahead, Escape returns focus to the trigger).

  Props: `options` ({ value, label }[] with translated labels), `bind:value`,
  `legend` (translated name, the trigger's accessible name; omit it when a
  `<Label for={id}>` names the field), `id` (on the trigger, for that label),
  `placeholder` (shown while no option is chosen), `required` (announced on the
  trigger; the hidden input needs a name to take part in form validation),
  `class`.
-->
<script lang="ts" generics="T extends string">
  import * as Select from "$lib/components/ui/select/index.js";
  import { cn } from "$lib/utils.js";

  type Props = {
    options: readonly { value: T; label: string }[];
    value?: T;
    legend?: string;
    id?: string;
    placeholder?: string;
    required?: boolean;
    class?: string;
  };

  let {
    options,
    value = $bindable(),
    legend,
    id,
    placeholder = "",
    required = false,
    class: className,
  }: Props = $props();

  const selectedLabel = $derived(
    options.find((option) => option.value === value)?.label ?? placeholder,
  );
</script>

<div class={cn("w-full sm:max-w-xs", className)}>
  <Select.Root type="single" bind:value items={[...options]} {required}>
    <Select.Trigger
      {id}
      aria-label={legend}
      aria-required={required || undefined}
    >
      {selectedLabel}
    </Select.Trigger>
    <Select.Content>
      {#each options as option (option.value)}
        <Select.Item value={option.value} label={option.label} />
      {/each}
    </Select.Content>
  </Select.Root>
</div>
