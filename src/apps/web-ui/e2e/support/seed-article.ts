import fs from "node:fs";
import { newApi, postJson, postMultipart } from "./api-client";
import { storageStatePath } from "./auth";
import { FIXTURES } from "./fixtures-media";

export type SeededArticle = { id: number; title: string; categoryName: string };

/** One category and one article with a cover and an embedded image, so the
 *  article screens are scanned with real markup. Created once per run. */
export async function seedArticle(): Promise<SeededArticle> {
  const admin = await newApi(storageStatePath("admin"));
  const categoryName = `A11y ${Date.now()}`;
  const category = await postJson<{ id: number }>(
    admin,
    "/api/articles/categories",
    { name: categoryName },
  );
  const image = await postMultipart<{ id: number }>(
    admin,
    "/api/articles/media",
    {
      kind: "image",
      file: {
        name: "cover.png",
        mimeType: "image/png",
        buffer: fs.readFileSync(FIXTURES.coverPng),
      },
    },
  );
  const title = `A11y article ${Date.now()}`;
  const article = await postJson<{ id: number }>(
    admin,
    "/api/articles/articles",
    {
      title,
      category_id: category.id,
      cover_media_id: image.id,
      body: `# Heading\n\nA paragraph with a [link](https://example.test).\n\n![A test pattern](media://${image.id})\n\n- one\n- two`,
    },
  );
  await admin.dispose();
  return { id: article.id, title, categoryName };
}
