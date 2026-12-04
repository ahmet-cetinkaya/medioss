<!--
  @component
  Length filter control for the Library screen (spec 0014 FR-001, FR-012).
-->
<script lang="ts">
  import FilterSelect from "$lib/components/filters/filter-select.svelte";
  import type { DurationBand } from "$lib/api/meditation-types";
  import { t } from "$lib/i18n/locale.svelte";
  import { libraryMessages as m } from "./library.messages";
  import { libraryQuery } from "$lib/library/library-query.svelte";

  const options = $derived([
    { value: "" as const, label: t(m.lengthAll) },
    { value: "under10" as const, label: t(m.lengthUnder10) },
    { value: "10to20" as const, label: t(m.length10to20) },
    { value: "over20" as const, label: t(m.lengthOver20) },
  ]);

  // The address is the one source of truth: the select only reads it and
  // pushes a change, so mounting never rewrites the address.
  const read = () => libraryQuery.duration ?? "";
  const write = (value: string) =>
    libraryQuery.setDuration(value === "" ? null : (value as DurationBand));
</script>

<FilterSelect {options} bind:value={read, write} legend={t(m.lengthLegend)} />
