import type { Token } from "../settings/json-tokens";
import { collectTokens } from "./collect-tokens";

/** The pieces of a file for whkd, each with the name of its kind. A `#` starts a comment everywhere. */
const PIECES = new RegExp(
  [
    String.raw`(?<comment>#[^\r\n]*)`,
    String.raw`(?<word>(?<=^[ \t]*)\.\w+)`,
    String.raw`(?<name>(?<=^[ \t]*)[^\s.:[\]#][^\r\n:[#]*?(?=[ \t]*(?:[:[]|$)))`,
    String.raw`(?<text>"[^"#\r\n]*"?|'[^'#\r\n]*'?)`,
    String.raw`(?<number>\b\d[\w.]*)`,
    String.raw`(?<sign>[{}()[\]:;|&]+)`,
    String.raw`(?<other>\w+|[^])`,
  ].join("|"),
  "gm",
);

/**
 * Splits a file for whkd into pieces that differ in colour. Together they are the same text.
 *
 * @param text - The file, or a line of it. It may have mistakes.
 * @returns The pieces.
 */
export function toWhkdrcTokens(text: string): Token[] {
  return collectTokens(text, PIECES);
}
