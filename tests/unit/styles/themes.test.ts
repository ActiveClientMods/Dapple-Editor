import { describe, expect, test } from "bun:test";
import { contrast, type Oklch } from "../support/oklch";

const css = await Bun.file(new URL("../../../src/styles/themes.css", import.meta.url)).text();

/** One colour of a pair, such as `oklch(46% 0.1 65)`. */
const COLOR = String.raw`oklch\(([\d.]+)% ([\d.]+) ([\d.]+)\)`;
/** A token that is a pair of colours. */
const PAIR = new RegExp(String.raw`--([\w-]+): light-dark\(${COLOR}, ${COLOR}\);`, "g");
/** A theme with its name and its colours. */
const THEME = /\[data-theme="(\w+)"\] \{([^}]+)\}/g;

/** The colours of a theme by the name of their token, the light one first. */
type Pairs = ReadonlyMap<string, readonly [Oklch, Oklch]>;

/**
 * Reads the colours of a theme.
 *
 * @param text - The part of the file with them.
 * @returns The colours.
 */
function readPairs(text: string): Pairs {
  const pairs = new Map<string, readonly [Oklch, Oklch]>();
  for (const [, name = "", ...numbers] of text.matchAll(PAIR)) {
    const [l1 = 0, c1 = 0, h1 = 0, l2 = 0, c2 = 0, h2 = 0] = numbers.map(Number);
    pairs.set(name, [
      [l1 / 100, c1, h1],
      [l2 / 100, c2, h2],
    ]);
  }
  return pairs;
}

/** All themes by their name. */
const themes = Array.from(css.matchAll(THEME), ([, name = "", text = ""]) => [name, readPairs(text)] as const);

const SURFACES = ["paper", "side", "sheet", "raised", "hover", "selected"];
/** What lies on which surface, and the contrast that WCAG AA asks for. */
const RULES = [
  { on: SURFACES, what: ["text", "text-muted", "action", "danger", "warning"], least: 4.5 },
  {
    on: ["paper", "sheet", "hover", "selected"],
    what: ["code-name", "code-text", "code-number", "code-word"],
    least: 4.5,
  },
  { on: ["action", "action-hover"], what: ["on-action"], least: 4.5 },
  { on: ["paper", "side", "sheet", "raised", "hover"], what: ["control-rule"], least: 3 },
  // These lines only divide, so it is enough to see them
  { on: ["paper", "side", "sheet"], what: ["rule"], least: 1.2 },
];

/** The colours of the four kinds of words in a file. */
const CODE = ["code-name", "code-text", "code-number", "code-word"];
/** How far two of them have to be apart, so that nobody takes one for the other. */
const APART = 0.08;

/**
 * Measures how different two colours look.
 *
 * @param one - A colour.
 * @param other - Another one.
 * @returns Their distance in OKLab. Black and white have 1.
 */
function distance(one: Oklch, other: Oklch): number {
  const [a, b] = [one, other].map(([lightness, chroma, hue]) => {
    const angle = (hue * Math.PI) / 180;
    return [lightness, chroma * Math.cos(angle), chroma * Math.sin(angle)];
  });
  return Math.hypot(...(a ?? []).map((value, index) => value - (b?.[index] ?? 0)));
}

/** Every colour that a component can use. */
const NAMES = [...new Set(RULES.flatMap(({ on, what }) => [...on, ...what]))].sort();

describe.each(themes)("Given the theme %s", (_theme, pairs) => {
  describe("When a component uses a colour", () => {
    test("Then the theme has it, and no other ones", () => {
      expect([...pairs.keys()].sort()).toEqual(NAMES);
    });
  });

  describe.each([
    ["light", 0],
    ["dark", 1],
  ] as const)("When the %s side is shown", (_name, mode) => {
    for (const { on, what, least } of RULES) {
      test.each(on.flatMap((surface) => what.map((ink) => [ink, surface] as const)))(
        `Then %s on %s has a contrast of at least ${least}`,
        (ink, surface) => {
          const [front, back] = [pairs.get(ink)?.[mode], pairs.get(surface)?.[mode]];
          if (!front || !back) throw new Error("A colour is missing.");
          expect(contrast(front, back)).toBeGreaterThanOrEqual(least);
        },
      );
    }

    test.each(CODE.flatMap((one, index) => CODE.slice(index + 1).map((other) => [one, other] as const)))(
      "Then %s and %s can be told apart",
      (one, other) => {
        const [first, second] = [pairs.get(one)?.[mode], pairs.get(other)?.[mode]];
        if (!first || !second) throw new Error("A colour is missing.");
        expect(distance(first, second)).toBeGreaterThanOrEqual(APART);
      },
    );
  });
});

describe("Given the file with the themes", () => {
  describe("When it is read", () => {
    test("Then it has a light and a dark side for each of nine themes", () => {
      expect(themes).toHaveLength(9);
      expect(themes[0]?.[0]).toBe("plain");
    });
  });
});

describe("Given black and white", () => {
  describe("When their contrast is worked out", () => {
    test("Then it is the highest there is", () => {
      expect(contrast([0, 0, 0], [1, 0, 0])).toBeCloseTo(21, 1);
    });
  });
});
