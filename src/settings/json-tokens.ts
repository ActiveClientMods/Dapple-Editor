/** What a piece of a settings file is. */
export type TokenKind = "name" | "text" | "number" | "word" | "comment" | "sign" | "other";

/** A piece of a line that has one colour. */
export interface Token {
  /** What it is. */
  readonly kind: TokenKind;
  /** Its text. */
  readonly text: string;
}

/** Splits a text into pieces. Together they are the same text. */
export type Splitter = (text: string) => Token[];

/**
 * The pieces of JSON with comments, each with the name of its kind. Something that isn't finished also
 * counts, as the file can have a mistake.
 */
const PIECES = new RegExp(
  [
    String.raw`(?<comment>//[^\r\n]*|/\*[^]*?(?:\*/|$))`,
    String.raw`(?<name>"(?:[^"\\\r\n]|\\.)*"(?=\s*:))`,
    String.raw`(?<text>"(?:[^"\\\r\n]|\\.)*"?)`,
    String.raw`(?<number>-?\d[\d.eE+-]*)`,
    String.raw`(?<word>\b(?:true|false|null)\b)`,
    String.raw`(?<sign>[{}[\],:]+)`,
    String.raw`(?<other>[^]+?(?=["\d{}[\],:/-]|\b(?:true|false|null)\b|$))`,
  ].join("|"),
  "g",
);

/**
 * Splits the text of a settings file into pieces that differ in colour. Together they are the same text.
 *
 * @param text - The text. It may have mistakes.
 * @returns The pieces.
 */
export function toTokens(text: string): Token[] {
  return Array.from(text.matchAll(PIECES), (match) => {
    const kind = Object.entries(match.groups ?? {}).find(([, piece]) => piece)?.[0] ?? "other";
    return { kind: kind as TokenKind, text: match[0] };
  });
}

/**
 * Splits a text into lines and those into pieces. A comment can go over several lines.
 *
 * @param text - The text. It may have mistakes.
 * @param split - Splits it into pieces. Without it, the text is a settings file.
 * @returns The pieces of each line, without the ends of the lines.
 */
export function toLines(text: string, split: Splitter = toTokens): Token[][] {
  let line: Token[] = [];
  const lines = [line];
  for (const token of split(text)) {
    const [first = "", ...others] = token.text.split(/\r\n|\r|\n/);
    if (first) line.push({ kind: token.kind, text: first });
    for (const other of others) {
      line = other ? [{ kind: token.kind, text: other }] : [];
      lines.push(line);
    }
  }
  return lines;
}
