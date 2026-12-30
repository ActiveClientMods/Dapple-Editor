import { describe, expect, test } from "bun:test";
import { toLines, toTokens } from "../../../src/settings/json-tokens";

/**
 * Names the kind of each piece that isn't only space.
 *
 * @param text - The text.
 * @returns The kinds and the pieces.
 */
function kinds(text: string): string[] {
  return toTokens(text)
    .filter((token) => token.text.trim() !== "")
    .map((token) => `${token.kind} ${token.text.trim()}`);
}

describe("Given a text of a settings file", () => {
  describe("When it is split into pieces", () => {
    test("Then names, values and signs are told apart", () => {
      expect(kinds('{ "a": "b", "c" : -1.5e3, "d": [true, null] }')).toEqual([
        "sign {",
        'name "a"',
        "sign :",
        'text "b"',
        "sign ,",
        'name "c"',
        "sign :",
        "number -1.5e3",
        "sign ,",
        'name "d"',
        "sign :",
        "sign [",
        "word true",
        "sign ,",
        "word null",
        "sign ]",
        "sign }",
      ]);
    });

    test("Then what looks like something else in a text or a comment belongs to it", () => {
      expect(kinds(String.raw`"a\"b // 1": "https://a.b/1" // "c": 2`)).toEqual([
        String.raw`name "a\"b // 1"`,
        "sign :",
        'text "https://a.b/1"',
        'comment // "c": 2',
      ]);
    });
  });

  describe("When it is split into lines", () => {
    test("Then a comment over several lines is one in each of them", () => {
      expect(toLines("/* a\r\n\r\nb */\n1")).toEqual([
        [{ kind: "comment", text: "/* a" }],
        [],
        [{ kind: "comment", text: "b */" }],
        [{ kind: "number", text: "1" }],
      ]);
    });
  });
});

describe("Given any text, also with mistakes", () => {
  describe("When its pieces are put together again", () => {
    test("Then nothing is lost", () => {
      for (const text of [
        "",
        " ",
        '{ "a',
        "nothing / here",
        "/* open",
        "- , truely null1",
        '"a\\',
        "\u{feff}{}\t\u00e4 1x",
      ]) {
        expect(
          toTokens(text)
            .map((token) => token.text)
            .join(""),
        ).toBe(text);
      }
    });
  });
});
