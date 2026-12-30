import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { toScriptTokens } from "../../../src/hotkeys/script-tokens";
import { toLines } from "../../../src/settings/json-tokens";

/**
 * Splits a text and leaves out what has no colour.
 *
 * @param text - The text.
 * @returns The kind and the text of each piece.
 */
function colour(text: string): string[] {
  return toScriptTokens(text)
    .filter(({ kind }) => kind !== "other" && kind !== "sign")
    .map(({ kind, text: piece }) => `${kind}: ${piece}`);
}

describe("Given a script", () => {
  describe("When it is split", () => {
    test("Then the pieces together are the same script, also in lines", () => {
      const script = readFileSync(resolve(import.meta.dir, "../../fixtures/hotkeys.ahk"), "utf-8");
      expect(
        toScriptTokens(script)
          .map(({ text }) => text)
          .join(""),
      ).toBe(script);
      expect(toLines(script, toScriptTokens)).toHaveLength(script.split("\n").length);
    });
  });

  describe("When a line is split", () => {
    test.each([
      ['!h:: Komorebic("focus left") ; Left', ["name: !h", 'text: "focus left"', "comment: ; Left"]],
      ["  ~*F5:: return", ["name: ~*F5", "word: return"]],
      ["; !h:: old", ["comment: ; !h:: old"]],
      ["#HotIf x > 10", ["name: #HotIf", "number: 10"]],
      ['a := \'it\' . "`"x"', ["text: 'it'", 'text: "`"x"']],
      ["Run(a;b)", []],
    ])("Then %s has the right colours", (line, expected) => {
      expect(colour(line)).toEqual(expected);
    });
  });

  describe("When a comment has several lines", () => {
    test("Then nothing in it is code", () => {
      expect(colour("/*\n!x:: old\n*/\n!y:: Reload")).toEqual(["comment: /*\n!x:: old\n*/", "name: !y"]);
    });
  });
});
