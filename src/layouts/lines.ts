import type { Task } from "./layout";
import type { Rectangle } from "./rectangle";
import { divide } from "./tracks";

/**
 * Puts windows next to each other.
 *
 * @param area - The area to fill.
 * @param count - How many windows there are. Without any, nothing is returned.
 * @param ratios - The shares of the columns.
 * @returns The windows from left to right.
 */
export function sideBySide(area: Rectangle, count: number, ratios: readonly number[] = []): Rectangle[] {
  if (count < 1) return [];
  return divide(area.left, area.width, count, ratios).map(({ start, size }) => ({ ...area, left: start, width: size }));
}

/**
 * Puts windows below each other.
 *
 * @param area - The area to fill.
 * @param count - How many windows there are. Without any, nothing is returned.
 * @param ratios - The shares of the rows.
 * @returns The windows from top to bottom.
 */
export function belowEachOther(area: Rectangle, count: number, ratios: readonly number[] = []): Rectangle[] {
  if (count < 1) return [];
  return divide(area.top, area.height, count, ratios).map(({ start, size }) => ({ ...area, top: start, height: size }));
}

/**
 * The layout "Columns".
 *
 * @param task - The windows and the area.
 * @returns The windows from left to right.
 */
export function columns({ area, count, options }: Task): Rectangle[] {
  return sideBySide(area, count, options.columnRatios);
}

/**
 * The layout "Rows".
 *
 * @param task - The windows and the area.
 * @returns The windows from top to bottom.
 */
export function rows({ area, count, options }: Task): Rectangle[] {
  return belowEachOther(area, count, options.rowRatios);
}
