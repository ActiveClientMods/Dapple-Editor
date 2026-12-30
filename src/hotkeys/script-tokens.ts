import type { Token, TokenKind } from "../settings/json-tokens";

/**
 * The pieces of a script of AutoHotkey, each with the name of its kind. A `;` only starts a comment at the start of a
 * line or after a space, and then also inside of a text.
 */
const PIECES = new RegExp(
  [
    String.raw`(?<comment>(?<=^|[ \t]);[^\r\n]*|(?<=^[ \t]*)/\*[^]*?(?:\*/|$(?![^])))`,
    String.raw`(?<name>(?<=^[ \t]*)(?![;#])[^\s"'(){}][^\r\n"'(){}]*?(?=::)|(?<=^[ \t]*)#[A-Za-z]\w*)`,
    String.raw`(?<text>"(?:[^"${"`"}\r\n]|${"`"}.)*?(?:"|(?=[ \t];|$))|'(?:[^'${"`"}\r\n]|${"`"}.)*?(?:'|(?=[ \t];|$)))`,
    String.raw`(?<number>\b\d[\w.]*)`,
    String.raw`(?<word>\b(?:true|false|unset|global|static|local|if|else|return|while|for|loop|try|catch)\b)`,
    String.raw`(?<sign>::|[{}()[\],:=]+)`,
    String.raw`(?<other>\w+|[^])`,
  ].join("|"),
  "gmi",
);

/**
 * Splits a script into pieces that differ in colour. Together they are the same text.
 *
 * @param text - The script, or a line of it. It may have mistakes.
 * @returns The pieces.
 */
export function toScriptTokens(text: string): Token[] {
  const tokens: Token[] = [];
  for (const match of text.matchAll(PIECES)) {
    const kind = (Object.entries(match.groups ?? {}).find(([, piece]) => piece)?.[0] ?? "other") as TokenKind;
    const last = tokens.at(-1);
    // Most of the text has no colour, and one long piece is enough for it
    if (last?.kind === "other" && kind === "other") tokens[tokens.length - 1] = { kind, text: last.text + match[0] };
    else tokens.push({ kind, text: match[0] });
  }
  return tokens;
}
