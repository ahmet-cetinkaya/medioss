// Article body rendering: markdown + `media://` embeds, sanitized (spec
// FR-012, FR-013). One renderer serves the editor preview and the reading
// view, so the two cannot drift. Pure TS + DOMPurify over a provided
// `window`; no Svelte imports, so `bun test` can load it under jsdom.

import DOMPurify from "dompurify";
import { Marked } from "marked";

export interface EmbeddableMedia {
  id: number;
  kind: "image" | "audio" | "video";
}

export interface RenderArticleOptions {
  /** DOM window (the reading view's, or the test's happy-dom one). */
  window: Window;
  /** Media index by id; embeds resolving here render, others placeholder. */
  media: readonly EmbeddableMedia[];
  /** Authenticated media URL builder. */
  mediaUrl: (id: number) => string;
  /** Bilingual placeholder label. */
  missingMediaLabel: string;
}

const MISSING_MEDIA_CLASS = "article-media-missing";
const MEDIA_EMBED = /^media:\/\/(\d+)$/;

/** The only `src` value an embed may carry: this app's authenticated media route. */
const OWN_MEDIA_SOURCE = /^\/api\/articles\/media\/\d+$/;

/** A fresh instance per render, so renderer options never accumulate. */
function createMarked(options: RenderArticleOptions): Marked {
  const instance = new Marked({ gfm: true, breaks: false });
  const renderer = new instance.Renderer();
  renderer.image = ({ href, title, text }) => {
    const match = MEDIA_EMBED.exec(href ?? "");
    if (!match) {
      // A regular remote image reference stays an image, unprefixed URLs
      // removed by the sanitizer anyway.
      const alt = text ?? "";
      const titleAttr = title ? ` title="${title}"` : "";
      return `<img src="${href ?? ""}" alt="${alt}"${titleAttr} loading="lazy" />`;
    }
    const id = Number(match[1]);
    const medium = options.media.find((m) => m.id === id);
    if (!medium) {
      return `<span class="${MISSING_MEDIA_CLASS}" role="note">${options.missingMediaLabel}</span>`;
    }
    const url = options.mediaUrl(id);
    if (medium.kind === "image") {
      return `<img src="${url}" alt="${text ?? ""}" loading="lazy" />`;
    }
    // Audio and video render inline with standard controls (FR-012).
    return `<${medium.kind} src="${url}" controls preload="metadata"></${medium.kind}>`;
  };
  instance.use({ renderer });
  return instance;
}

/** Renders one article body to sanitized HTML. */
export function renderArticleHtml(
  markdown: string,
  options: RenderArticleOptions,
): string {
  const raw = createMarked(options).parse(markdown, { async: false }) as string;
  const purify = DOMPurify(options.window);
  purify.addHook("uponSanitizeAttribute", (_node, attribute) => {
    // Authors may not style with the app's utility classes (overlay phishing),
    // and media sources may only point at the app's own media route (an
    // off-site source would let an author track readers).
    const isForeignClass =
      attribute.attrName === "class" &&
      attribute.attrValue !== MISSING_MEDIA_CLASS;
    const isForeignSource =
      attribute.attrName === "src" &&
      !OWN_MEDIA_SOURCE.test(attribute.attrValue);
    if (isForeignClass || isForeignSource) attribute.keepAttr = false;
  });
  return purify.sanitize(raw, {
    // Media embeds carry controls and source attributes; data and style
    // stay out.
    ALLOWED_TAGS: [
      "p",
      "br",
      "strong",
      "em",
      "del",
      "s",
      "code",
      "pre",
      "blockquote",
      "ul",
      "ol",
      "li",
      "h1",
      "h2",
      "h3",
      "h4",
      "h5",
      "h6",
      "a",
      "img",
      "audio",
      "video",
      "source",
      "span",
      "table",
      "thead",
      "tbody",
      "tr",
      "th",
      "td",
      "hr",
    ],
    ALLOWED_ATTR: [
      "href",
      "title",
      "alt",
      "src",
      "controls",
      "preload",
      "loading",
      "class",
      "role",
      "start",
      "colspan",
      "rowspan",
    ],
    // Links may be absolute http(s) or a same-origin path; media `src` is
    // restricted to the app's own media route in the hook above.
    ADD_URI_SAFE_ATTR: ["start", "loading", "preload", "colspan", "rowspan"],
    ALLOWED_URI_REGEXP: /^(?:https?:\/\/|\/(?![/\\]))/i,
  });
}
