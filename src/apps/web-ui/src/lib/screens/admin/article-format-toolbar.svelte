<!--
  @component
  Markdown formatting toolbar for the article body: one icon button per
  action (name and shortcut announced) plus a preview toggle. It only reports
  what was pressed; the editor owns the text.

  Props: `onFormat(action)`, `previewing` (bindable), `controls` (id of the
  body field the buttons act on).
-->
<script lang="ts">
  import type { IconName } from "$lib/components/icons/icon-name";
  import { IconButton } from "$lib/components/ui/icon-button/index.js";
  import {
    ariaKeyShortcuts,
    FORMAT_ACTIONS,
    FORMAT_SHORTCUTS,
    type FormatAction,
  } from "$lib/articles/markdown-format";
  import type { StringMessage } from "$lib/i18n/message";
  import { t } from "$lib/i18n/translate";
  import { articlesAdminMessages as m } from "../articles/articles.messages";

  let {
    onFormat,
    previewing = $bindable(true),
    controls,
  }: {
    onFormat: (action: FormatAction) => void;
    previewing?: boolean;
    controls: string;
  } = $props();

  const BUTTONS: Record<
    FormatAction,
    { icon: IconName; label: StringMessage }
  > = {
    bold: { icon: "text-bold", label: m.formatBold },
    italic: { icon: "text-italic", label: m.formatItalic },
    heading: { icon: "text-heading", label: m.formatHeading },
    link: { icon: "link-simple", label: m.formatLink },
    list: { icon: "list-bullets", label: m.formatList },
    quote: { icon: "quotes", label: m.formatQuote },
    code: { icon: "code", label: m.formatCode },
  };
</script>

<div
  role="group"
  aria-label={t(m.formatToolbar)}
  class="flex flex-wrap items-center gap-2"
>
  {#each FORMAT_ACTIONS as action (action)}
    {@const { icon, label } = BUTTONS[action]}
    <IconButton
      {icon}
      label={t(label)}
      title={`${t(label)} (${FORMAT_SHORTCUTS[action].label})`}
      aria-controls={controls}
      aria-keyshortcuts={ariaKeyShortcuts(action)}
      onclick={() => onFormat(action)}
    />
  {/each}
  <IconButton
    icon="eye"
    label={t(m.previewToggle)}
    title={t(m.previewToggle)}
    pressed={previewing}
    filled={previewing}
    onclick={() => (previewing = !previewing)}
  />
</div>
