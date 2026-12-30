import type { Token, TokenKind } from "../settings/json-tokens";

/**
 * Splits a text with a pattern. Neighbours without a colour become one piece, as most of a text has none.
 *
 * @param text - The text.
 * @param pieces - Finds the pieces. Each group has the name of a kind, and together they match everything.
 * @returns The pieces.
 */
export function collectTokens(text: string, pieces: RegExp): Token[] {
  const tokens: Token[] = [];
  for (const match of text.matchAll(pieces)) {
    const kind = (Object.entries(match.groups ?? {}).find(([, piece]) => piece)?.[0] ?? "other") as TokenKind;
    const last = tokens.at(-1);
    if (last?.kind === "other" && kind === "other") tokens[tokens.length - 1] = { kind, text: last.text + match[0] };
    else tokens.push({ kind, text: match[0] });
  }
  return tokens;
}
