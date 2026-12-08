import { describe, expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { renderArticleHtml } from "./render-article-html";

// The renderer needs a DOM window for DOMPurify.
const window = new JSDOM("").window;

const MEDIA = [
  { id: 1, kind: "image" as const },
  { id: 2, kind: "audio" as const },
  { id: 3, kind: "video" as const },
];

function render(markdown: string): string {
  return renderArticleHtml(markdown, {
    window: window as unknown as Window,
    media: MEDIA,
    mediaUrl: (id) => `/api/articles/media/${id}`,
    missingMediaLabel: "Media no longer available",
  });
}

describe("renderArticleHtml", () => {
  test("maps media embeds to img audio and video elements", () => {
    const html = render("![](media://1)\n\n![](media://2)\n\n![](media://3)");
    expect(html).toContain('<img src="/api/articles/media/1"');
    expect(html).toContain("<audio");
    expect(html).toContain('src="/api/articles/media/2"');
    expect(html).toContain("controls");
    expect(html).toContain("<video");
    expect(html).toContain('src="/api/articles/media/3"');
  });

  test("renders a placeholder for an unknown embed id", () => {
    const html = render("![](media://99)");
    expect(html).toContain("article-media-missing");
    expect(html).not.toContain("<audio");
  });

  test("strips script content and event handlers", () => {
    const html = render(
      '<script>window.pwned = true</script>\n\n<img src="media://1" onerror="pwn()">\n\n[a](javascript:alert(1))',
    );
    expect(html).not.toContain("<script");
    expect(html).not.toContain("onerror");
    expect(html).not.toContain("javascript:");
  });

  test("removes iframes, inline handlers and javascript: URLs", () => {
    const html = render(
      '<iframe src="https://evil.example"></iframe>\n\n<p onclick="pwn()" onmouseover="pwn()">hi</p>\n\n[x](JavaScript:alert(1))\n\n![](javascript:alert(1))',
    );
    expect(html).not.toMatch(/<iframe/i);
    expect(html).not.toMatch(/\son\w+=/i);
    expect(html).not.toMatch(/javascript:/i);
    expect(html).toContain("hi");
  });

  test("drops foreign classes, data: sources and protocol-relative links", () => {
    const html = render(
      '<a href="//evil.example/x" class="fixed inset-0 z-50">x</a>\n\n<img src="data:image/svg+xml;base64,AAAA">',
    );
    expect(html).not.toContain("fixed");
    expect(html).not.toContain("data:");
    expect(html).not.toContain("//evil.example");
  });

  test("drops off-site media sources so authors cannot track readers", () => {
    const html = render("![x](https://tracker.example/p.png)");
    expect(html).not.toContain("tracker.example");
  });

  test("keeps list start and media attributes", () => {
    const html = render("3. three\n4. four");
    expect(html).toContain('start="3"');
  });

  test("keeps the missing-media placeholder class", () => {
    expect(render("![](media://99)")).toContain(
      'class="article-media-missing"',
    );
  });

  test("renders plain markdown structure", () => {
    const html = render("# Başlık\n\n- one\n- two\n\n**bold**");
    expect(html).toContain("<h1>");
    expect(html).toContain("<li>");
    expect(html).toContain("<strong>");
  });

  test("renders triple stars as bold and italic together", () => {
    const html = render("a ***word*** b");
    expect(html).toContain("<strong>word</strong>");
    expect(html).toMatch(/<em>\s*<strong>word<\/strong>\s*<\/em>/);
  });
});
