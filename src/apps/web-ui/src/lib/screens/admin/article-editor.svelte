<!--
  @component
  Article editor: title, category, optional cover, and a Markdown body with a
  live preview that uses the same renderer as the reading view. Media is
  uploaded first and embedded as `![](media://<id>)` at the caret.
-->
<script lang="ts">
  import {
    DESCRIPTION_MAX_LENGTH,
    articleMediaUrl,
    createArticle,
    updateArticle,
    uploadArticleMedia,
    deleteOrphanArticleMedia,
    type ArticleCategory,
    type ArticleDetail,
    type ArticleMedia,
  } from "$lib/api/articles";
  import {
    embedMarkdown,
    insertEmbed,
    isEmbedded,
  } from "$lib/articles/insert-embed";
  import {
    actionForKey,
    applyFormat,
    changedSpan,
    type FormatAction,
  } from "$lib/articles/markdown-format";
  import { renderArticleHtml } from "$lib/articles/render-article-html";
  import Dropdown from "$lib/components/dropdown.svelte";
  import { announce } from "$lib/components/feedback/announcer.svelte";
  import InlineMessage from "$lib/components/feedback/inline-message.svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import { Input } from "$lib/components/ui/input/index.js";
  import { Label } from "$lib/components/ui/label/index.js";
  import { Textarea } from "$lib/components/ui/textarea/index.js";
  import { tick } from "svelte";
  import { actionMessages } from "$lib/i18n/common.messages";
  import { t } from "$lib/i18n/translate";
  import {
    articlesAdminMessages as m,
    articlesMessages as reading,
  } from "../articles/articles.messages";
  import ArticleFormatToolbar from "./article-format-toolbar.svelte";

  const TITLE_MAX_LENGTH = 200;
  const COVER_ACCEPT = "image/*";

  let {
    article,
    categories,
    defaultCategoryId,
    onDone,
  }: {
    article: ArticleDetail | null;
    categories: ArticleCategory[];
    defaultCategoryId: number | undefined;
    onDone: () => Promise<void>;
  } = $props();

  let title = $state(article?.title ?? "");
  let categoryId = $state<number | undefined>(
    article?.category_id ?? defaultCategoryId ?? categories[0]?.id,
  );
  let description = $state(article?.description ?? "");
  let body = $state(article?.body ?? "");
  let coverId = $state<number | null>(article?.cover_media_id ?? null);
  let media = $state<ArticleMedia[]>(article?.media ?? []);
  let bodyField = $state<HTMLTextAreaElement | null>(null);
  // Uploads of this editing session; the server refuses to delete any that a
  // saved article has claimed, so discarding them is always safe to attempt.
  let sessionUploadIds: number[] = [];
  let showPreview = $state(true);
  let busy = $state(false);
  let error = $state<"upload" | "save" | null>(null);

  const canSave = $derived(
    !busy && title.trim() !== "" && categoryId !== undefined,
  );
  const previewHtml = $derived(
    renderArticleHtml(body, {
      window,
      media,
      mediaUrl: articleMediaUrl,
      missingMediaLabel: t(reading.missingMedia),
    }),
  );

  async function upload(kind: ArticleMedia["kind"], file: File) {
    busy = true;
    error = null;
    try {
      const uploaded = await uploadArticleMedia(kind, file);
      media = [...media, uploaded];
      sessionUploadIds.push(uploaded.id);
      return uploaded;
    } catch {
      error = "upload";
      return null;
    } finally {
      busy = false;
    }
  }

  async function insertMedia(kind: ArticleMedia["kind"], file: File) {
    const uploaded = await upload(kind, file);
    if (!uploaded) return;
    body = insertEmbed(
      body,
      bodyField?.selectionStart ?? null,
      embedMarkdown(uploaded.id),
    );
  }

  /** Replaces `value` through the browser's editing command, so Ctrl+Z undoes
   *  the formatting; setting `.value` would skip the undo stack. */
  function editWithUndo(field: HTMLTextAreaElement, value: string) {
    const span = changedSpan(field.value, value);
    if (!span) return;
    const { from, to, insert } = span;
    field.focus();
    field.setSelectionRange(from, to);
    const done =
      insert === ""
        ? document.execCommand("delete")
        : document.execCommand("insertText", false, insert);
    if (!done) body = value;
  }

  async function formatBody(action: FormatAction) {
    if (!bodyField) return;
    const result = applyFormat(action, {
      value: body,
      start: bodyField.selectionStart,
      end: bodyField.selectionEnd,
    });
    editWithUndo(bodyField, result.value);
    await tick();
    bodyField.focus();
    bodyField.setSelectionRange(result.start, result.end);
  }

  function formatOnShortcut(event: KeyboardEvent) {
    const action = actionForKey(event);
    if (!action) return;
    event.preventDefault();
    void formatBody(action);
  }

  async function chooseCover(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    if (!file) return;
    const replacedId = coverId;
    const uploaded = await upload("image", file);
    if (!uploaded) return;
    coverId = uploaded.id;
    // An embedded cover stays: discarding it would break the body's embed.
    if (
      replacedId !== null &&
      sessionUploadIds.includes(replacedId) &&
      !isEmbedded(body, replacedId)
    ) {
      await discardUnsavedUpload(replacedId);
    }
  }

  async function discardUnsavedUpload(id: number) {
    sessionUploadIds = sessionUploadIds.filter((uploadId) => uploadId !== id);
    media = media.filter((item) => item.id !== id);
    try {
      await deleteOrphanArticleMedia(id);
    } catch {
      // The hourly server sweep removes what this cleanup could not.
    }
  }

  async function cancel() {
    await Promise.all(sessionUploadIds.map(discardUnsavedUpload));
    await onDone();
  }

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (!canSave || categoryId === undefined) return;
    busy = true;
    error = null;
    const payload = {
      title: title.trim(),
      description: description.trim(),
      category_id: categoryId,
      cover_media_id: coverId,
      body,
    };
    try {
      if (article) await updateArticle(article.id, payload);
      else await createArticle(payload);
      announce(t(m.saved));
      await onDone();
    } catch {
      error = "save";
    } finally {
      busy = false;
    }
  }
</script>

<form class="flex flex-col gap-4" onsubmit={save}>
  <div class="grid grid-cols-1 gap-2">
    <Label for="article-title">{t(m.titleLabel)}</Label>
    <Input
      id="article-title"
      bind:value={title}
      maxlength={TITLE_MAX_LENGTH}
      autocomplete="off"
      required
    />
  </div>
  <div class="grid grid-cols-1 gap-2">
    <Label for="article-description">{t(m.descriptionLabel)}</Label>
    <Textarea
      id="article-description"
      bind:value={description}
      maxlength={DESCRIPTION_MAX_LENGTH}
      rows={3}
      aria-describedby="article-description-hint"
    />
    <p id="article-description-hint" class="text-sm text-ink-muted">
      {t(m.descriptionHint)}
      <span aria-hidden="true">
        {t(m.descriptionCount, {
          count: [...description].length,
          max: DESCRIPTION_MAX_LENGTH,
        })}
      </span>
    </p>
  </div>
  <div class="grid grid-cols-1 gap-2">
    <Label for="article-category">{t(m.categoryLabel)}</Label>
    <Dropdown
      id="article-category"
      options={categories.map((category) => ({
        value: String(category.id),
        label: category.name,
      }))}
      bind:value={
        () => String(categoryId), (picked) => (categoryId = Number(picked))
      }
      required
      class="sm:max-w-none"
    />
  </div>
  <div class="flex flex-wrap items-center gap-3">
    <Label for="article-cover">{t(m.coverLabel)}</Label>
    <input
      id="article-cover"
      type="file"
      accept={COVER_ACCEPT}
      onchange={chooseCover}
      disabled={busy}
    />
    {#if coverId !== null}
      <img src={articleMediaUrl(coverId)} alt="" class="h-16 rounded-tile" />
      <Button
        type="button"
        variant="secondary"
        onclick={() => (coverId = null)}
      >
        {t(m.removeCover)}
      </Button>
    {/if}
  </div>
  <div class={["grid grid-cols-1 gap-4", showPreview && "lg:grid-cols-2"]}>
    <div class="grid grid-cols-1 gap-2">
      <Label for="article-body">{t(m.bodyLabel)}</Label>
      <ArticleFormatToolbar
        controls="article-body"
        onFormat={(action) => void formatBody(action)}
        onInsertMedia={(kind, file) => void insertMedia(kind, file)}
        {busy}
        bind:previewing={showPreview}
      />
      <Textarea
        id="article-body"
        bind:ref={bodyField}
        bind:value={body}
        onkeydown={formatOnShortcut}
        rows={12}
        class="font-mono"
      />
    </div>
    {#if showPreview}
      <section
        aria-labelledby="article-preview-heading"
        class="flex flex-col gap-2"
      >
        <h3 id="article-preview-heading" class="text-ink-strong font-medium">
          {t(m.previewHeading)}
        </h3>
        <!-- Sanitized by renderArticleHtml (DOMPurify allowlist). -->
        <div class="article-body">{@html previewHtml}</div>
      </section>
    {/if}
  </div>
  {#if busy}<InlineMessage role="status">{t(m.uploading)}</InlineMessage>{/if}
  {#if error}
    <InlineMessage tone="error" role="alert">
      {t(error === "upload" ? m.uploadFailed : m.saveFailed)}
    </InlineMessage>
  {/if}
  <div class="flex gap-3">
    <Button type="submit" disabled={!canSave}>{t(actionMessages.save)}</Button>
    <Button type="button" variant="secondary" onclick={() => void cancel()}>
      {t(actionMessages.cancel)}
    </Button>
  </div>
</form>
