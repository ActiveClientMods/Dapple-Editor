import { describe, expect, test } from "bun:test";
import { arrange, isKnownLayout, LAYOUT_NAMES } from "../../../src/layouts/arrange";
import { PLAIN_OPTIONS } from "../../../src/layouts/layout";

const area = { left: -1920, top: 40, width: 1919, height: 1041 };

describe.each([...LAYOUT_NAMES])("Given the layout %s and no windows", (name) => {
  describe("When they are arranged", () => {
    test("Then there is nothing to draw", () => {
      expect(arrange(name, { area, count: 0, focused: 0, options: PLAIN_OPTIONS })).toEqual([]);
    });
  });
});

describe.each(LAYOUT_NAMES.filter((name) => name !== "Scrolling"))("Given the layout %s", (name) => {
  describe("When 1 to 12 windows are arranged with uneven sizes", () => {
    test("Then they fill the whole area without a gap", () => {
      const options = { ...PLAIN_OPTIONS, columnRatios: [0.37], rowRatios: [0.61] };
      for (let count = 1; count <= 12; count++) {
        const windows = arrange(name, { area, count, focused: 0, options }, "HorizontalAndVertical");

        expect(windows).toHaveLength(count);
        const covered = windows.reduce((sum, { width, height }) => sum + width * height, 0);
        expect(covered).toBe(area.width * area.height);
        for (const { left, top, width, height } of windows) {
          expect(left).toBeGreaterThanOrEqual(area.left);
          expect(top).toBeGreaterThanOrEqual(area.top);
          expect(left + width).toBeLessThanOrEqual(area.left + area.width);
          expect(top + height).toBeLessThanOrEqual(area.top + area.height);
        }
      }
    });
  });
});

describe("Given the name of a layout from the settings file", () => {
  describe("When Dapple looks it up", () => {
    test("Then it knows the layouts it can draw", () => {
      expect(isKnownLayout("BSP")).toBeTrue();
    });

    test("Then it doesn't know others, not even names that every object has", () => {
      expect(isKnownLayout("Spiral")).toBeFalse();
      expect(isKnownLayout("toString")).toBeFalse();
    });
  });
});
