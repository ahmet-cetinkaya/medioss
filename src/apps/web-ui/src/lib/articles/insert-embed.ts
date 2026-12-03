/** The Markdown embed for an uploaded medium. */
export const embedMarkdown = (mediaId: number): string =>
  `![](media://${mediaId})`;

/**
 * Whether `body` embeds the medium, so discarding the file would break it.
 * Matches the link target, so an embed with alt text counts too.
 */
export const isEmbedded = (body: string, mediaId: number): boolean =>
  body.includes(`](media://${mediaId})`);

/**
 * Inserts `embed` into `body` at `caret` (end of body when the caret is
 * unknown), on its own paragraph so it renders as a block.
 */
export function insertEmbed(
  body: string,
  caret: number | null,
  embed: string,
): string {
  const at = Math.min(Math.max(caret ?? body.length, 0), body.length);
  const before = body.slice(0, at);
  const after = body.slice(at);
  const lead = before === "" || before.endsWith("\n\n") ? "" : "\n\n";
  const trail = after === "" || after.startsWith("\n\n") ? "" : "\n\n";
  return `${before}${lead}${embed}${trail}${after}`;
}
