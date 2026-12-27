<!--
  @component
  What stands after the loaded part of a list (spec 0017 FR-006 to FR-016):
  _Load more_ while more items follow, the end of the list once a list that
  needed more than one batch is complete.

  `automatic` loads the next batch when the user comes within one visible
  length of it. Leave it off where something else stands below the list.
  `row` places the control as the last item of a sideways card row; render it
  inside the row's `<ul>`.
-->
<script lang="ts" generics="T">
  import { tick, untrack } from "svelte";
  import { failureMessage } from "$lib/api/failure";
  import { announce } from "$lib/components/feedback/announcer.svelte";
  import InlineMessage from "$lib/components/feedback/inline-message.svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import { t } from "$lib/i18n/locale.svelte";
  import type { PagedList } from "$lib/list/paged-list.svelte";
  import { verticalScrollRoot } from "$lib/list/scroll-root";
  import { loadMoreMessages as m } from "./load-more.messages";

  type Props = {
    list: PagedList<T>;
    /** The list's name, already translated. */
    name: string;
    automatic?: boolean;
    row?: boolean;
    /** Said before each batch's message, which would otherwise cut off what
     *  the screen announced just before it (FR-023). */
    summary?: string;
  };

  let { list, name, automatic = false, row = false, summary }: Props = $props();

  let wrapper = $state<HTMLElement | null>(null);
  let endText = $state<HTMLElement | null>(null);
  /** More follows, or what is loaded could not be read again. */
  const pending = $derived(list.next !== null || list.failure !== null);
  let button = $state<HTMLElement | null>(null);
  /** Whether this list has needed more than one batch, or a second try
   *  (FR-010): what ends it then has a text that can take the focus. */
  let continued = $state(false);
  /** A keyboard user inside the list moves on to *Load more* and past it, so
   *  nothing loads by itself then (FR-013). */
  let keyboardInside = $state(false);

  $effect(() => {
    if (pending) continued = true;
    else if (list.loading && list.items.length === 0) continued = false;
  });

  /** The element that holds both the items and this control. */
  const listElement = (control: HTMLElement) =>
    row ? control.parentElement : control.closest("[data-region-state]");

  // The last batch removes the button, so its focus is read before the DOM
  // changes and passed on to what now ends the list (FR-010).
  $effect.pre(() => {
    if (pending || !button || document.activeElement !== button) return;
    const container = wrapper?.parentElement ?? null;
    void tick().then(() => {
      if (row)
        container?.lastElementChild
          ?.querySelector<HTMLElement>("a[href], button")
          ?.focus();
      else endText?.focus();
    });
  });

  $effect(() => {
    const scope = wrapper && listElement(wrapper);
    if (!automatic || !scope) return;
    const enter = (event: Event) => {
      keyboardInside = (event.target as Element).matches(":focus-visible");
    };
    const leave = (event: Event) => {
      const next = (event as FocusEvent).relatedTarget as Element | null;
      // A menu or dialog of an item is drawn at the end of the page. A dialog
      // that holds the whole list is not one of those.
      const portal = next?.closest("[data-dialog-portal]");
      if (portal && !portal.contains(scope)) return;
      if (!scope.contains(next)) keyboardInside = false;
    };
    scope.addEventListener("focusin", enter);
    scope.addEventListener("focusout", leave);
    return () => {
      scope.removeEventListener("focusin", enter);
      scope.removeEventListener("focusout", leave);
    };
  });

  async function loadNext() {
    const added = await list.loadMore();
    if (added === null) {
      if (list.failure)
        announce(t(failureMessage(list.failure, m.loadFailed).message));
      return;
    }
    announce(
      [
        summary,
        t(m.loaded, { count: added }),
        list.next === null && t(m.endOfList),
      ]
        .filter(Boolean)
        .join(". "),
    );
  }

  // Observing again after every batch also fills a visible area that the
  // loaded part does not (FR-007). A failure stops it until the user retries.
  $effect(() => {
    const target = wrapper;
    if (!automatic || !target || list.next === null) return;
    if (list.loading || list.failure || keyboardInside) return;
    const root = row ? target.parentElement : verticalScrollRoot(target);
    const margin = row
      ? `0px ${root?.clientWidth ?? 0}px 0px 0px`
      : `0px 0px ${root?.clientHeight ?? window.innerHeight}px 0px`;
    const observer = new IntersectionObserver(
      (entries) => {
        if (!entries.some((entry) => entry.isIntersecting)) return;
        observer.disconnect();
        untrack(() => void loadNext());
      },
      { root, rootMargin: margin },
    );
    observer.observe(target);
    return () => observer.disconnect();
  });
</script>

{#snippet control()}
  {#if list.failure}
    <InlineMessage tone="error">
      {t(failureMessage(list.failure, m.loadFailed).message)}
    </InlineMessage>
  {/if}
  <!-- Not `disabled` while loading: a disabled button drops focus (FR-014). -->
  <Button
    bind:ref={button}
    variant="secondary"
    aria-label={t(list.failure ? m.retryNamed : m.loadMoreNamed, { name })}
    aria-busy={list.loading || undefined}
    onclick={() => void loadNext()}
  >
    {#if list.loading}
      <span
        aria-hidden="true"
        class="me-2 size-4 shrink-0 rounded-full border-2 border-current border-r-transparent motion-safe:animate-spin"
      ></span>
    {/if}
    {t(list.failure ? m.tryAgain : m.loadMore)}
  </Button>
{/snippet}

{#if row}
  {#if pending}
    <li
      bind:this={wrapper}
      class="flex shrink-0 snap-start flex-col items-center justify-center gap-2"
    >
      {@render control()}
    </li>
  {/if}
{:else if pending}
  <div bind:this={wrapper} class="flex flex-col items-center gap-2">
    {@render control()}
  </div>
{:else if continued && list.items.length > 0}
  <p
    bind:this={endText}
    tabindex="-1"
    class="focus-ring text-center text-sm text-ink-muted"
  >
    {t(m.endOfList)}
  </p>
{/if}
