import { describe, expect, test } from "bun:test";
import type { JsonValue } from "../../../src/backend/generated/serde_json/JsonValue";
import { type Curve, isOwnCurve, namedCurve, ownCurve, startingHandles, toHandles } from "../../../src/settings/curves";
import recorded from "../../fixtures/curves.json";

/** How far the preview may be from komorebi. The windows moved 760 pixels, so a pixel is more than 0.001. */
const TOLERANCE = 0.008;

/**
 * Finds the curve of a style.
 *
 * @param style - The style as in the settings file.
 * @returns The curve.
 */
function curveOf(style: JsonValue): Curve | undefined {
  const handles = toHandles(style);
  return handles ? ownCurve(handles) : namedCurve(style as string);
}

describe("Given the curves that were recorded from a moving window", () => {
  describe("When the preview draws them", () => {
    for (const { style, samples } of recorded) {
      test(`Then ${JSON.stringify(style)} is the same`, () => {
        const curve = curveOf(style);
        for (const [time, value] of samples as [number, number][]) {
          expect(Math.abs((curve?.(time) ?? NaN) - value)).toBeLessThan(TOLERANCE);
        }
      });
    }

    test("Then all start and end at the same place", () => {
      for (const { style } of recorded) {
        const curve = curveOf(style);
        expect(curve?.(0)).toBeCloseTo(0, 2);
        expect(curve?.(1)).toBeCloseTo(1, 5);
      }
    });
  });
});

describe("Given a style that nobody measured", () => {
  describe("When its curve is looked for", () => {
    test("Then there is none", () => {
      for (const name of ["", "EaseInSomething", "Sine", "EaseOut"]) expect(namedCurve(name)).toBeUndefined();
      expect(ownCurve([1.5, 0, 0.5, 1])).toBeUndefined();
      expect(ownCurve([0.5, 0, -0.1, 1])).toBeUndefined();
    });
  });
});

describe("Given a value of a style", () => {
  describe("When its handles are read", () => {
    test("Then only four numbers have some", () => {
      expect(toHandles([0, 1, 0.5, 2])).toEqual([0, 1, 0.5, 2]);
      for (const value of [[0, 1, 2], [0, 1, 2, "3"], "Linear", undefined]) expect(toHandles(value)).toBeUndefined();
    });
  });
});

describe("Given a named style that becomes an own curve", () => {
  describe("When handles are needed to start with", () => {
    test("Then they come close to it, if this is possible", () => {
      const names = recorded.map(({ style }) => style).filter((style) => typeof style === "string");
      const possible = names.filter((name) => !/Elastic|Bounce|InOutQuint/.test(name));
      expect(possible).toHaveLength(24);
      for (const name of possible) {
        const [named, own] = [namedCurve(name), ownCurve(startingHandles(name))];
        for (let time = 0; time <= 1; time += 0.05) {
          expect(Math.abs((named?.(time) ?? NaN) - (own?.(time) ?? NaN))).toBeLessThan(0.035);
        }
      }
    });

    test("Then any other style starts with a calm curve", () => {
      for (const style of ["EaseInBounce", "EaseInOutQuint", "Unknown", undefined]) {
        expect(startingHandles(style)).toEqual([0.25, 0.1, 0.25, 1]);
      }
      expect(startingHandles([1, 2, 0, 4])).toEqual([1, 2, 0, 4]);
    });
  });
});

describe("Given a list in the schema", () => {
  describe("When it is described", () => {
    test("Then only four numbers with a decimal point are an own curve", () => {
      const item = { kind: "number", isWhole: false, smallest: null, largest: null } as const;
      expect(isOwnCurve({ kind: "list", item, fewest: 4, most: 4 })).toBeTrue();
      expect(isOwnCurve({ kind: "list", item, fewest: 4, most: null })).toBeFalse();
      expect(isOwnCurve({ kind: "list", item: { ...item, isWhole: true }, fewest: 4, most: 4 })).toBeFalse();
    });
  });
});
