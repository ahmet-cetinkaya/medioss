import fs from "node:fs";
import { postJson, postMultipart, type Api } from "../e2e/support/api-client";
import {
  ARTICLE_AUDIO,
  ARTICLE_IMAGE,
  ARTICLE_VIDEO,
  ARTICLE_VIDEO_BLOCK,
  DEMO_ARTICLE_CATEGORIES,
  type DemoFiles,
} from "./demo-content";

type Id = { id: number };
type MediaKind = "image" | "audio" | "video";

async function uploadMedia(
  admin: Api,
  kind: MediaKind,
  name: string,
  mimeType: string,
  file: string,
): Promise<number> {
  const media = await postMultipart<Id>(admin, "/api/articles/media", {
    kind,
    file: { name, mimeType, buffer: fs.readFileSync(file) },
  });
  return media.id;
}

/** Creates the demo article categories and articles with covers and embeds. */
export async function seedDemoArticles(
  admin: Api,
  files: DemoFiles,
): Promise<void> {
  const audio = await uploadMedia(
    admin,
    "audio",
    "tone.mp3",
    "audio/mpeg",
    files.tone,
  );
  const video =
    files.clip === null
      ? null
      : await uploadMedia(admin, "video", "clip.mp4", "video/mp4", files.clip);
  // Articles reuse the program photos: there is one per program and none spare.
  let articleIndex = 0;
  for (const demoCategory of DEMO_ARTICLE_CATEGORIES) {
    const category = await postJson<Id>(admin, "/api/articles/categories", {
      name: demoCategory.name,
    });
    for (const article of demoCategory.articles) {
      const photos = files.covers;
      const coverFile = photos[articleIndex % photos.length];
      const inlineFile = photos[(articleIndex + 1) % photos.length];
      articleIndex += 1;
      const cover = await uploadMedia(
        admin,
        "image",
        "cover.jpg",
        "image/jpeg",
        coverFile,
      );
      const inline = await uploadMedia(
        admin,
        "image",
        "inline.jpg",
        "image/jpeg",
        inlineFile,
      );
      await postJson(admin, "/api/articles/articles", {
        title: article.title,
        description: article.description,
        category_id: category.id,
        cover_media_id: cover,
        body: article.body
          .replaceAll(ARTICLE_AUDIO, String(audio))
          .replaceAll(
            video === null ? ARTICLE_VIDEO_BLOCK : ARTICLE_VIDEO,
            video === null ? "" : String(video),
          )
          .replaceAll(ARTICLE_IMAGE, String(inline)),
      });
    }
  }
}
