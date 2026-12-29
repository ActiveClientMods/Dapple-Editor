import { describe, expect, test } from "bun:test";
import { arrange, LAYOUT_NAMES } from "../../../src/layouts/arrange";
import { PLAIN_OPTIONS } from "../../../src/layouts/layout";
import { inset, type Rectangle } from "../../../src/layouts/rectangle";
import { type RecordedLayout, readRecordedLayouts } from "../support/recorded-layouts";

/**
 * Arranges the windows of a recorded case, with the gaps around them.
 *
 * @param recorded - The case.
 * @returns Where Dapple would draw the windows.
 */
function draw({ layout, area, padding, gap, windows, focused, options, flip }: RecordedLayout): Rectangle[] {
  const task = {
    area: inset(area, padding),
    count: windows.length,
    focused,
    options: { ...PLAIN_OPTIONS, ...options },
  };
  return arrange(layout, task, flip).map((window) => inset(window, gap));
}

const recorded = readRecordedLayouts();

describe.each([...LAYOUT_NAMES])("Given what a real komorebi did with the layout %s", (name) => {
  const cases = recorded.filter(({ layout }) => layout === name);

  describe("When Dapple arranges the same windows", () => {
    test("Then every window is in the same place, to the pixel", () => {
      expect(cases.length).toBeGreaterThan(20);
      for (const one of cases) expect({ ...one, windows: draw(one) }).toEqual(one);
    });
  });
});
