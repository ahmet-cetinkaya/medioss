<!--
  @component
  Statistics content (FR-063–FR-065, PB-11). The date-range popover (presets
  or a custom from/to, default All time) drives one load; the summary always shows the four figures (zeros included,
  FR-065) and the practiced days list each day's calendar date exactly as the
  server reports it (formatCalendarDay, never shifted) with its minutes.
-->
<script lang="ts">
  import {
    fetchStatistics,
    type StatisticsRange,
    type UserStatistics,
  } from "$lib/api/meditation";
  import { type ServerReason } from "$lib/api/server-reason";
  import {
    failureMessage,
    NETWORK_OR_SERVER_REASONS,
    reasonOf,
  } from "$lib/api/failure";
  import RegionState from "$lib/components/feedback/region-state.svelte";
  import RangePopover from "$lib/components/filters/range-popover.svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import { Panel } from "$lib/components/ui/panel/index.js";
  import { formatCalendarDay } from "$lib/i18n/formatting/date-time-format";
  import { formatNumber } from "$lib/i18n/formatting/number-format";
  import { locale, t } from "$lib/i18n/locale.svelte";
  import { ROUTES } from "$lib/navigation/routes";
  import { buildHeatmap, monthMarks, weeksThatFit } from "./practice-heatmap";
  import { statsMessages as m } from "./stats.messages";

  let range = $state<StatisticsRange>("all");
  let statistics = $state<UserStatistics | null>(null);
  let failure = $state<ServerReason | null>(null);
  let request = 0;

  const status = $derived(failure ? "error" : statistics ? "ready" : "loading");

  const ranges = $derived([
    { value: "today" as const, label: t(m.rangeToday) },
    { value: "last30" as const, label: t(m.rangeLast30) },
    { value: "all" as const, label: t(m.rangeAll) },
  ]);

  const figures = $derived(
    statistics
      ? [
          {
            label: m.totalMinutes,
            value: statistics.total_minutes,
            unit: "minute",
          },
          { label: m.totalDays, value: statistics.total_days, unit: "day" },
          {
            label: m.currentStreak,
            value: statistics.current_streak,
            unit: "day",
          },
          {
            label: m.longestStreak,
            value: statistics.longest_streak,
            unit: "day",
          },
        ]
      : [],
  );

  const errorMessage = $derived(
    t(
      failureMessage(failure, m.loadFailed, {
        specificReasons: NETWORK_OR_SERVER_REASONS,
      }).message,
    ),
  );

  // The heatmap's "today" is the browser's calendar day, as the server's
  // calendar is built from the offset the client sends.
  const localToday = () => {
    const now = new Date();
    const pad = (value: number) => String(value).padStart(2, "0");
    return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
  };
  // Cell 20px + gap 4px per week column; the label column is 2.5rem wide.
  const CELL_PITCH_PX = 24;
  const LABEL_COLUMN_PX = 48;
  let heatmapWidth = $state(0);
  const weeks = $derived(
    statistics
      ? buildHeatmap(
          statistics.calendar,
          range,
          localToday(),
          weeksThatFit(heatmapWidth - LABEL_COLUMN_PX, CELL_PITCH_PX),
        )
      : [],
  );
  const marks = $derived(monthMarks(weeks));
  const monthName = (date: string) =>
    formatCalendarDay(date, locale.current, { month: "short" });
  // 2024-01-01 is a Monday; Monday, Wednesday, Friday label rows 1, 3, 5.
  const WEEKDAY_LABEL_ROWS = [0, 2, 4];
  const weekdayName = (row: number) =>
    formatCalendarDay(`2024-01-0${row + 1}`, locale.current, {
      weekday: "short",
    });
  // Newest week at the right edge: start scrolled to the end.
  const scrollToNewest = (node: HTMLElement) => {
    node.scrollLeft = node.scrollWidth;
  };
  // A month name sits one grid gap right of the weekday cover; a name left of
  // that is being pushed out by the next month and would show cut.
  const MONTH_NAME_GAP_PX = 4;
  const SUBPIXEL_TOLERANCE_PX = 1;
  // `_marks` is only there so the names are checked again when they change.
  const hideCutMonthNames = (node: HTMLElement, _marks: unknown) => {
    const update = () => {
      const cover = node.querySelector("[data-month-cover]");
      if (!cover) return;
      const edge =
        cover.getBoundingClientRect().right +
        MONTH_NAME_GAP_PX -
        SUBPIXEL_TOLERANCE_PX;
      for (const name of node.querySelectorAll<HTMLElement>(
        "[data-month-name]",
      ))
        name.style.visibility =
          name.getBoundingClientRect().left < edge ? "hidden" : "";
    };
    update();
    node.addEventListener("scroll", update, { passive: true });
    // A resize moves the weekday cover and the names without a scroll.
    const resizeObserver = new ResizeObserver(update);
    resizeObserver.observe(node);
    return {
      update: () => requestAnimationFrame(update),
      destroy: () => {
        node.removeEventListener("scroll", update);
        resizeObserver.disconnect();
      },
    };
  };
  const levelClasses = [
    "bg-surface-solid/50 ring-1 ring-inset ring-ink-muted/25",
    "bg-accent-fill/25",
    "bg-accent-fill/50",
    "bg-accent-fill/75",
    "bg-accent-fill",
  ];
  const cellLabel = (date: string, minutes: number) =>
    `${formatCalendarDay(date, locale.current)}: ${withUnit(minutes, "minute")}`;

  const withUnit = (value: number, unit: string) =>
    formatNumber(value, locale.current, {
      style: "unit",
      unit,
      unitDisplay: "long",
    });

  async function load(selected: StatisticsRange) {
    const id = ++request;
    statistics = null;
    failure = null;
    try {
      const result = await fetchStatistics(selected);
      if (id === request) statistics = result;
    } catch (error) {
      if (id === request) failure = reasonOf(error);
    }
  }

  $effect(() => {
    void load(range);
  });
</script>

<div class="flex flex-col gap-6">
  <div>
    <RangePopover
      options={ranges}
      bind:value={range}
      name="stats-range"
      legend={t(m.rangeLegend)}
    />
  </div>

  <RegionState
    {status}
    minHeight="20rem"
    {errorMessage}
    onRetry={() => void load(range)}
  >
    {#if statistics}
      <div class="flex flex-col gap-6">
        <Panel aria-labelledby="stats-summary-heading">
          {#snippet heading()}
            <h2 id="stats-summary-heading" class="text-heading text-ink-strong">
              {t(m.summaryHeading)}
            </h2>
          {/snippet}
          <dl class="grid grid-cols-2 gap-4 lg:grid-cols-4">
            {#each figures as figure (figure.label)}
              <div
                class="flex flex-col gap-1 rounded-tile bg-surface-solid/50 p-4"
              >
                <dt class="text-label text-ink-muted">{t(figure.label)}</dt>
                <dd class="text-title-lg font-semibold text-ink-strong">
                  {withUnit(figure.value, figure.unit)}
                </dd>
              </div>
            {/each}
          </dl>
        </Panel>

        <Panel aria-labelledby="stats-days-heading">
          {#snippet heading()}
            <h2 id="stats-days-heading" class="text-heading text-ink-strong">
              {t(m.daysHeading)}
            </h2>
          {/snippet}
          <RegionState
            status={statistics.calendar.length ? "ready" : "empty"}
            minHeight="8rem"
            emptyTitle={t(m.noPracticeTitle)}
            emptyText={t(m.noPracticeText)}
          >
            {#snippet emptyAction()}
              <Button variant="secondary" href={ROUTES.library.path}>
                {t(m.openLibrary)}
              </Button>
            {/snippet}
            <div
              role="region"
              aria-label={t(m.heatmapLabel)}
              tabindex="0"
              bind:clientWidth={heatmapWidth}
              use:scrollToNewest
              use:hideCutMonthNames={marks}
              class="overflow-x-auto rounded-md p-1.5 focus-visible:outline-2 focus-visible:outline-accent-strong"
            >
              <div class="flex w-max flex-col gap-3">
                <div
                  class="grid gap-1 text-xs text-ink-body"
                  style="grid-template-columns: 2.5rem repeat({weeks.length}, 1.25rem); grid-template-rows: 1rem repeat(7, 1.25rem);"
                >
                  <!-- Covers month names that scroll under the weekday column. -->
                  <span
                    aria-hidden="true"
                    data-month-cover
                    class="sticky left-0 z-10 col-start-1 row-start-1 bg-surface-solid"
                  ></span>
                  <!-- The wrapper spans the month, so its name sticks beside the weekday column only while that month is in view. -->
                  {#each marks as mark (mark.column)}
                    <div
                      aria-hidden="true"
                      class="row-start-1"
                      style="grid-column: {mark.column + 2} / span {mark.span};"
                    >
                      <span
                        data-month-name
                        class="sticky left-11 whitespace-nowrap"
                      >
                        {monthName(mark.date)}
                      </span>
                    </div>
                  {/each}
                  {#each WEEKDAY_LABEL_ROWS as row (row)}
                    <span
                      aria-hidden="true"
                      class="sticky left-0 z-10 col-start-1 self-center bg-surface-solid"
                      style="grid-row-start: {row + 2};"
                    >
                      {weekdayName(row)}
                    </span>
                  {/each}
                  {#each weeks as week, weekIndex (weekIndex)}
                    {#each week as cell, dayIndex (dayIndex)}
                      {#if cell}
                        <div
                          role="img"
                          aria-label={cellLabel(cell.date, cell.minutes)}
                          title={cellLabel(cell.date, cell.minutes)}
                          class="rounded-[4px] {levelClasses[cell.level]}"
                          style="grid-column-start: {weekIndex +
                            2}; grid-row-start: {dayIndex + 2};"
                        ></div>
                      {/if}
                    {/each}
                  {/each}
                </div>
              </div>
            </div>
            <div
              class="mt-3 flex items-center gap-2 ps-12 text-xs text-ink-body"
              aria-hidden="true"
            >
              <span>{t(m.heatmapLess)}</span>
              {#each levelClasses as levelClass, level (level)}
                <span
                  class="size-4 rounded-[4px] {levelClass}"
                  data-level={level}
                ></span>
              {/each}
              <span>{t(m.heatmapMore)}</span>
            </div>
          </RegionState>
        </Panel>
      </div>
    {/if}
  </RegionState>
</div>
