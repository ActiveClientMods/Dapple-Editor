import { readFileSync } from "node:fs";
import type { LayoutName } from "../../../src/layouts/arrange";
import type { Flip } from "../../../src/layouts/flip";
import type { LayoutOptions } from "../../../src/layouts/layout";
import type { Rectangle } from "../../../src/layouts/rectangle";

/** Left, top, width and height. */
type Numbers = [left: number, top: number, width: number, height: number];

/** One line of the recording. What is left out had its default value. */
interface Line {
  /** The layout. */
  layout: LayoutName;
  /** How it was mirrored. */
  flip?: Flip;
  /** The options from the settings file. */
  options?: Partial<LayoutOptions>;
  /** The part of the monitor for the workspace. */
  area: Numbers;
  /** The workspace padding. */
  padding: number;
  /** The space on each side of a window: its padding and, with borders, their width and offset. */
  gap: number;
  /** The number of the focused window. */
  focused: number;
  /** Where komorebi put the windows. */
  windows: Numbers[];
}

/** One arrangement of windows that komorebi made. */
export interface RecordedLayout extends Omit<Line, "area" | "windows"> {
  /** The part of the monitor for the workspace. */
  area: Rectangle;
  /** Where komorebi put the windows. */
  windows: Rectangle[];
}

/**
 * Gives four numbers their names.
 *
 * @param numbers - Left, top, width and height.
 * @returns The rectangle.
 */
function toRectangle([left, top, width, height]: Numbers): Rectangle {
  return { left, top, width, height };
}

/**
 * Reads the arrangements that a real komorebi made. `docs/layouts.md` says how they were recorded.
 *
 * @returns All of them.
 */
export function readRecordedLayouts(): RecordedLayout[] {
  const text = readFileSync(new URL("../layouts/recorded-layouts.jsonl", import.meta.url), "utf8");
  return text
    .trim()
    .split("\n")
    .map((line) => JSON.parse(line) as Line)
    .map((line) => ({ ...line, area: toRectangle(line.area), windows: line.windows.map(toRectangle) }));
}
