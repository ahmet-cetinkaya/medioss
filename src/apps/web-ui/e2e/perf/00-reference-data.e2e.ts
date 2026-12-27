// Spec 0013 reference data set: tops the seeded instance up to the counts in
// the spec's Terminology (50 meditations in 5 programs, 1000 mood entries,
// 500 history rows, 200 articles with 3 images each, 20 sounds). It only adds
// what is missing, so a rerun on the same instance does nothing.
import fs from "node:fs";
import {
  getAllItems,
  getJson,
  postJson,
  postMultipart,
  type Api,
} from "../support/api-client";
import { loginAs } from "../support/auth";
import { FIXTURES } from "../support/fixtures-media";
import { resetMeasures } from "../support/perf";
import { expect, test } from "../support/test-fixture";

test.setTimeout(30 * 60_000);

const TARGET = {
  programs: 5,
  meditations: 50,
  moodEntries: 1000,
  completions: 500,
  articles: 200,
  imagesPerArticle: 3,
  sounds: 20,
} as const;

type Named = { id: number; name?: string; title?: string };

async function topUpPrograms(admin: Api): Promise<Named[]> {
  const programs = await getAllItems<Named>(admin, "/api/meditation/programs");
  for (let n = programs.length; n < TARGET.programs; n += 1) {
    programs.push(
      await postMultipart<Named>(admin, "/api/meditation/programs", {
        title: `Perf program ${n + 1}`,
      }),
    );
  }
  return programs;
}

async function topUpMeditations(
  admin: Api,
  programs: Named[],
): Promise<number[]> {
  const have = (await getJson<unknown[]>(admin, "/api/meditation/library"))
    .length;
  const tone = fs.readFileSync(FIXTURES.toneMp3);
  const created: number[] = [];
  for (let n = 0; n < TARGET.meditations - have; n += 1) {
    const meditation = await postMultipart<{ id: number }>(
      admin,
      "/api/meditation/audio",
      {
        name: `Perf meditation ${have + n + 1}`,
        program_id: String(programs[n % programs.length].id),
        file: { name: "tone.mp3", mimeType: "audio/mpeg", buffer: tone },
      },
    );
    created.push(meditation.id);
  }
  return created;
}

const MOOD_PAGE = 100;

async function countMood(member: Api): Promise<number> {
  let total = 0;
  let cursor: string | null = null;
  do {
    const url: string = `/api/mood?limit=${MOOD_PAGE}${cursor ? `&cursor=${encodeURIComponent(cursor)}` : ""}`;
    const page: { items: unknown[]; next_cursor: string | null } =
      await getJson(member, url);
    total += page.items.length;
    cursor = page.next_cursor;
  } while (cursor);
  return total;
}

async function topUpMood(member: Api): Promise<void> {
  const have = await countMood(member);
  for (let n = have; n < TARGET.moodEntries; n += 1) {
    await postJson(member, "/api/mood", { score: (n % 5) + 1 });
  }
}

async function topUpCompletions(
  member: Api,
  meditationId: number,
): Promise<void> {
  const DAY_MS = 24 * 60 * 60_000;
  const MINUTES_MS = 10 * 60_000;
  for (let n = 0; n < TARGET.completions; n += 1) {
    const start = Date.now() - ((n + 1) * DAY_MS) / 4;
    await postJson(member, `/api/meditation/${meditationId}/completion`, {
      started_at: new Date(start).toISOString(),
      finished_at: new Date(start + MINUTES_MS).toISOString(),
    });
  }
}

async function topUpArticles(admin: Api): Promise<void> {
  const existing = await getJson<unknown[]>(admin, "/api/articles/articles");
  if (existing.length >= TARGET.articles) return;
  const category = await postJson<{ id: number }>(
    admin,
    "/api/articles/categories",
    {
      name: `Perf ${Date.now()}`,
    },
  );
  const image = fs.readFileSync(FIXTURES.coverPng);
  const upload = async () =>
    (
      await postMultipart<{ id: number }>(admin, "/api/articles/media", {
        kind: "image",
        file: { name: "cover.png", mimeType: "image/png", buffer: image },
      })
    ).id;
  for (let n = existing.length; n < TARGET.articles; n += 1) {
    const ids = [];
    for (let k = 0; k < TARGET.imagesPerArticle; k += 1)
      ids.push(await upload());
    await postJson(admin, "/api/articles/articles", {
      title: `Perf article ${n + 1}`,
      category_id: category.id,
      cover_media_id: ids[0],
      body: `# Perf article ${n + 1}\n\n${"A paragraph of text. ".repeat(40)}\n\n${ids
        .map((id) => `![image](media://${id})`)
        .join("\n\n")}`,
    });
  }
}

async function topUpSounds(admin: Api): Promise<void> {
  const sounds = await getJson<unknown[]>(admin, "/api/soundscape/sounds");
  const categories = await getJson<{ id: number }[]>(
    admin,
    "/api/soundscape/categories",
  );
  const loop = fs.readFileSync(FIXTURES.loopOgg);
  for (let n = sounds.length; n < TARGET.sounds; n += 1) {
    await postMultipart(admin, "/api/soundscape/sounds", {
      name: `Perf sound ${n + 1}`,
      category_id: String(categories[0].id),
      file: { name: "loop.ogg", mimeType: "audio/ogg", buffer: loop },
    });
  }
}

test("top up the seeded instance to the reference data set", async () => {
  resetMeasures();
  const admin = await loginAs("admin");
  const member = await loginAs("member");

  const programs = await topUpPrograms(admin);
  const created = await topUpMeditations(admin, programs);
  const library = await getJson<{ id: number }[]>(
    admin,
    "/api/meditation/library",
  );
  await topUpMood(member);
  await topUpCompletions(member, created[0] ?? library[0].id);
  await topUpArticles(admin);
  await topUpSounds(admin);

  const counts = {
    meditations: (await getJson<unknown[]>(member, "/api/meditation/library"))
      .length,
    mood: await countMood(member),
    articles: (await getJson<unknown[]>(member, "/api/articles/articles"))
      .length,
    sounds: (await getJson<unknown[]>(member, "/api/soundscape/sounds")).length,
  };
  expect(counts.meditations).toBeGreaterThanOrEqual(TARGET.meditations);
  expect(counts.mood).toBeGreaterThanOrEqual(TARGET.moodEntries);
  expect(counts.articles).toBeGreaterThanOrEqual(TARGET.articles);
  expect(counts.sounds).toBeGreaterThanOrEqual(TARGET.sounds);
});
