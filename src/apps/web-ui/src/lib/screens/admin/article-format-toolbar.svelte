<!--
  @component
  Markdown formatting toolbar for the article body: one icon button per
  action (name and shortcut announced), three icon buttons that pick an image,
  audio or video file to embed, and a preview toggle. It only reports what
  was chosen; the editor owns the text and the upload.

  Props: `onFormat(action)`, `onInsertMedia(kind, file)`, `previewing`
  (bindable), `controls` (id of the body field the buttons act on),
  `busy` (an upload runs: the media buttons wait).
-->
<script lang="ts">
  import type { ArticleMedia } from "$lib/api/articles";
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
    onInsertMedia,
    busy = false,
  }: {
    onFormat: (action: FormatAction) => void;
    onInsertMedia: (kind: ArticleMedia["kind"], file: File) => void;
    previewing?: boolean;
    controls: string;
    busy?: boolean;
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

  const MEDIA_BUTTONS: {
    kind: ArticleMedia["kind"];
    icon: IconName;
    label: StringMessage;
    accept: string;
  }[] = [
    { kind: "image", icon: "image", label: m.insertImage, accept: "image/*" },
    {
      kind: "audio",
      icon: "speaker-high",
      label: m.insertAudio,
      accept: "audio/*",
    },
    {
      kind: "video",
      icon: "video-camera",
      label: m.insertVideo,
      accept: "video/*",
    },
  ];

  // One hidden file input per kind, opened by its icon button.
  const pickers: Partial<Record<ArticleMedia["kind"], HTMLInputElement>> = {};

  function chosen(kind: ArticleMedia["kind"], event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    if (file) onInsertMedia(kind, file);
  }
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
  {#each MEDIA_BUTTONS as { kind, icon, label, accept } (kind)}
    <IconButton
      {icon}
      label={t(label)}
      title={t(label)}
      disabled={busy}
      onclick={() => pickers[kind]?.click()}
    />
    <input
      bind:this={pickers[kind]}
      type="file"
      {accept}
      tabindex="-1"
      aria-hidden="true"
      class="hidden"
      onchange={(event) => chosen(kind, event)}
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
