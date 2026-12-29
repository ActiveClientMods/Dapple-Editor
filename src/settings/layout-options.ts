import type { Setting } from "../backend/generated/Setting";
import type { LayoutName } from "../layouts/arrange";
import { isKnownLayout } from "../layouts/arrange";
import { isObject, type JsonObject } from "./values";

/** The options that change something in a layout, see `docs/layouts.md`. */
const USED: Readonly<Record<LayoutName, readonly string[]>> = {
  BSP: ["column_ratios", "row_ratios"],
  Columns: ["column_ratios"],
  Rows: ["row_ratios"],
  VerticalStack: ["column_ratios", "row_ratios"],
  HorizontalStack: ["row_ratios", "column_ratios"],
  UltrawideVerticalStack: ["column_ratios", "row_ratios"],
  Grid: ["grid", "column_ratios"],
  RightMainVerticalStack: ["column_ratios", "row_ratios"],
  Scrolling: ["scrolling"],
};

/**
 * Finds the options that are worth a line for a layout.
 *
 * @param all - All options that komorebi knows.
 * @param layout - The layout.
 * @param value - The options in the file.
 * @returns Those that change this layout, and those that are in the file anyway. For an unknown layout,
 * these are all.
 */
export function optionsOf(all: readonly Setting[], layout: string, value: unknown): Setting[] {
  if (!isKnownLayout(layout)) return [...all];
  const inFile: JsonObject = isObject(value as JsonObject) ? (value as JsonObject) : {};
  const known = new Set(Object.values(USED).flat());
  return all.filter(({ name }) => USED[layout].includes(name) || name in inFile || !known.has(name));
}
