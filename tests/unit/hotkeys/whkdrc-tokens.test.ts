import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { toWhkdrcTokens } from "../../../src/hotkeys/whkdrc-tokens";
import { toLines } from "../../../src/settings/json-tokens";

/**
 * Splits a text and leaves out what has no colour.
 *
 * @param text - The text.
 * @returns The kind and the text of each piece.
 */
function colour(text: string): string[] {
  return toWhkdrcTokens(text)
    .filter(({ kind }) => kind !== "other" && kind !== "sign")
    .map(({ kind, text: piece }) => `${kind}: ${piece}`);
}

describe("Given a file for whkd", () => {
  describe("When it is split", () => {
    test("Then the pieces together are the same file, also in lines", () => {
      const file = readFileSync(resolve(import.meta.dir, "../../fixtures/whkdrc"), "utf-8");
      const all = toWhkdrcTokens(file).map(({ text }) => text);
      expect(all.join("")).toBe(file);
      expect(toLines(file, toWhkdrcTokens)).toHaveLength(file.split("\n").length);
    });
  });

  describe("When a line is split", () => {
    test.each([
      ["alt + h   : komorebic focus left # Left", ["name: alt + h", "comment: # Left"]],
      [".shell powershell", ["word: .shell"]],
      ["# alt + h : old", ["comment: # alt + h : old"]],
      ["  Invented Game : Ignore", ["name: Invented Game"]],
      ["alt + n [", ["name: alt + n"]],
      ["alt+n", ["name: alt+n"]],
      ["]", []],
      ['f9 : start "a b" 10 \'c\' # "', ["name: f9", 'text: "a b"', "number: 10", "text: 'c'", 'comment: # "']],
    ])("Then %s has the right colours", (line, expected) => {
      expect(colour(line)).toEqual(expected);
    });
  });
});
