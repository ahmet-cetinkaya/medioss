// Spec 0013 SC-5 (Play to first audio frame) and SC-6 (mixer slider to the
// changed gain). Gain is read from the audio element's `volume`, because the
// headless browser has no output device.
import { getAllItems, newApi } from "../support/api-client";
import { storageStatePath } from "../support/auth";
import { median, recordMeasure, RUNS_PER_MEASURE } from "../support/perf";
import { expect, test } from "../support/test-fixture";

test.use({ storageState: storageStatePath("member") });
test.setTimeout(10 * 60_000);

const PLAY_TARGET_MS = 2000;
const MIXER_TARGET_MS = 100;

test("Play to the first audio frame, warm cache (SC-5)", async ({ page }) => {
  const api = await newApi(storageStatePath("member"));
  const [first] = await getAllItems<{ id: number }>(
    api,
    "/api/meditation/library",
  );
  await api.dispose();
  const times: number[] = [];
  for (let run = 0; run <= RUNS_PER_MEASURE; run += 1) {
    await page.goto(`/player/${first.id}/`);
    await page.waitForFunction(
      () => (document.querySelector("audio")?.readyState ?? 0) >= 1,
    );
    const play = page.getByRole("button", { name: "Play", exact: true });
    await expect(play).toBeVisible();
    const started = Date.now();
    await play.click();
    await page.waitForFunction(() => {
      const audio = document.querySelector("audio");
      return Boolean(audio && !audio.paused && audio.currentTime > 0);
    });
    // The first run only fills the cache.
    if (run > 0) times.push(Date.now() - started);
  }
  recordMeasure("play-to-audio", median(times), "ms", PLAY_TARGET_MS);
});

test("mixer slider to the changed gain (SC-6)", async ({ page }) => {
  await page.goto("/soundscape/");
  const panel = page.getByRole("region", { name: "Current mix" });
  await page.getByRole("button", { name: "Random mix" }).click();
  await expect(page.getByText(/playing together/i)).toBeVisible();
  const slider = panel.getByRole("slider").nth(1);
  await slider.focus();
  const times: number[] = [];
  for (let run = 0; run < RUNS_PER_MEASURE; run += 1) {
    // The page notes when the key arrives, so the key press itself is not timed.
    await page.evaluate(() => {
      const audios = [
        ...document.querySelectorAll("audio"),
      ] as HTMLAudioElement[];
      const before = audios.map((audio) => audio.volume);
      const win = window as unknown as { __gain: Promise<number> };
      win.__gain = new Promise((resolve) => {
        window.addEventListener(
          "keydown",
          () => {
            const started = performance.now();
            const check = () => {
              if (audios.some((audio, i) => audio.volume !== before[i])) {
                resolve(performance.now() - started);
              } else {
                setTimeout(check, 1);
              }
            };
            check();
          },
          { capture: true, once: true },
        );
      });
    });
    await page.keyboard.press(run % 2 === 0 ? "ArrowRight" : "ArrowLeft");
    times.push(
      await page.evaluate(
        () => (window as unknown as { __gain: Promise<number> }).__gain,
      ),
    );
  }
  recordMeasure("mixer-gain-change", median(times), "ms", MIXER_TARGET_MS);
});
