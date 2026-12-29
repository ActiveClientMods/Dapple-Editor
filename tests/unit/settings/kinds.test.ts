import { describe, expect, test } from "bun:test";
import type { Kind } from "../../../src/backend/generated/Kind";
import { hasForm, kindInside, startingValue, variantOf } from "../../../src/settings/kinds";
import { EDGES, LAYOUT, THEME, WHOLE } from "../support/settings";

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
