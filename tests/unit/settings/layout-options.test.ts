import { describe, expect, test } from "bun:test";
import { optionsOf } from "../../../src/settings/layout-options";
import { describeSetting, WHOLE } from "../support/settings";

/** All options that komorebi knows, and one that Dapple doesn't. */
const ALL = ["column_ratios", "grid", "row_ratios", "scrolling", "brand_new"].map((name) =>
  describeSetting(name, WHOLE),
);

/**
 * Finds the names of the options that are shown.
 *
 * @param layout - The layout.
 * @param value - The options in the file.
 * @returns The names.
 */
function shown(layout: string, value?: unknown): string[] {
  return optionsOf(ALL, layout, value).map(({ name }) => name);
}

describe("Given the options of a layout", () => {
  test("When Dapple knows the layout, Then those that change nothing are left out", () => {
    expect(shown("Rows")).toEqual(["row_ratios", "brand_new"]);
    expect(shown("Scrolling")).toEqual(["scrolling", "brand_new"]);
  });

  test("When one of them is in the file anyway, Then it is shown", () => {
    expect(shown("Rows", { grid: { rows: 2 } })).toEqual(["grid", "row_ratios", "brand_new"]);
  });

  test("When Dapple doesn't know the layout, Then all are shown", () => {
    expect(shown("Spiral")).toHaveLength(ALL.length);
  });
});
