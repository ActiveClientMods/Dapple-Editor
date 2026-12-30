import { describe, expect, test } from "bun:test";
import type { Kind } from "../../../src/backend/generated/Kind";
import { convertValue, hasForm, kindInside, startingValue, toShare, variantOf } from "../../../src/settings/kinds";
import { EDGES, forEach, LAYOUT, SHARE, THEME, WHOLE } from "../support/settings";

describe("Given a kind of setting", () => {
  describe("When a value to start with is needed", () => {
    test("Then it has everything that komorebi needs, and nothing outdated", () => {
      expect(startingValue(LAYOUT)).toBe("BSP");
      expect(startingValue(EDGES)).toEqual({ left: 0, top: 0 });
      expect(startingValue(THEME)).toEqual({ palette: "Soft", name: "" });
      expect(startingValue({ kind: "list", item: WHOLE, fewest: 2, most: 2 })).toEqual([0, 0]);
    });

    test("Then a number is inside of its limits", () => {
      expect(startingValue({ kind: "number", isWhole: true, smallest: 1, largest: null })).toBe(1);
      expect(startingValue({ kind: "number", isWhole: true, smallest: null, largest: -5 })).toBe(-5);
      expect(startingValue(SHARE)).toBe(0.5);
    });
  });
});

describe("Given a number", () => {
  describe("When it lies between 0 and 1", () => {
    test("Then it is a part of a whole, and any other number is not", () => {
      expect(toShare(SHARE)).toEqual({ smallest: 0.1, largest: 0.9 });
      expect(toShare(WHOLE)).toBeUndefined();
      expect(toShare({ kind: "number", isWhole: false, smallest: 0, largest: 2 })).toBeUndefined();
      expect(toShare({ kind: "number", isWhole: false, smallest: null, largest: 1 })).toBeUndefined();
    });
  });
});

describe("Given a value with several variants", () => {
  const variants = THEME.kind === "variants" ? THEME.variants : [];

  describe("When its variant is looked for", () => {
    test("Then the fixed name decides", () => {
      expect(variantOf(variants, { palette: "Own" })?.title).toBe("Own");
      expect(variantOf(variants, { palette: "Unknown" })).toBeUndefined();
      expect(kindInside(THEME, { palette: "Own", colour: "#fff" }, "colour")).toEqual({ kind: "colour" });
      expect(kindInside(THEME, { palette: "Soft" }, "colour")).toEqual({ kind: "other" });
    });
  });

  describe("When a variant refuses names that it doesn't know", () => {
    test("Then a value with another name belongs to the next one", () => {
      const closed: Kind = { kind: "group", refusesOthers: true, settings: [] };
      expect(hasForm(closed, {})).toBeTrue();
      expect(hasForm(closed, { x: 1 })).toBeFalse();
    });
  });
});

describe("Given a value that changes its variant", () => {
  describe("When it is split up or put together", () => {
    test("Then it keeps what komorebi does", () => {
      expect(convertValue(forEach(WHOLE), 7)).toEqual({ movement: 7, transparency: 7 });
      expect(convertValue(WHOLE, { movement: 3, transparency: 5 })).toBe(3);
    });
  });

  describe("When the old value doesn't fit", () => {
    test("Then it starts anew", () => {
      expect(convertValue(forEach(WHOLE), "text")).toEqual({});
      expect(convertValue(WHOLE, {})).toBe(0);
      expect(convertValue(WHOLE, undefined)).toBe(0);
      const own = THEME.kind === "variants" ? THEME.variants.at(-1)?.kind : undefined;
      expect(convertValue(own ?? WHOLE, { palette: "Soft", name: "x" })).toEqual({ palette: "Own", colour: "#808080" });
    });
  });
});
