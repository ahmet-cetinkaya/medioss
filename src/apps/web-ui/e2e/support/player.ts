// Driving the Player: open a meditation, start it, jump to its end.
import type { Page } from "@playwright/test";
import { expect } from "./test-fixture";

export const playButton = (page: Page) =>
  page.getByRole("button", { name: "Play", exact: true });
export const pauseButton = (page: Page) =>
  page.getByRole("button", { name: "Pause", exact: true });
const seekSlider = (page: Page) =>
  page.getByRole("slider", { name: "Playback position" });

export async function openPlayer(page: Page, id: number): Promise<void> {
  await page.goto(`/player/?id=${id}`);
  await expect(seekSlider(page)).toBeVisible();
  await page.waitForFunction(
    () => (document.querySelector("audio")?.readyState ?? 0) >= 1,
  );
}

export async function startPlaying(page: Page): Promise<void> {
  await playButton(page).click();
  await expect(pauseButton(page)).toBeVisible();
  await page.waitForFunction(() => {
    const audio = document.querySelector("audio");
    return !!audio && !audio.paused && audio.currentTime > 0.3;
  });
}

export async function seekToEnd(page: Page): Promise<void> {
  await seekSlider(page).focus();
  await page.keyboard.press("End");
}
