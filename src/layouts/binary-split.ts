import type { Task } from "./layout";
import { belowEachOther, sideBySide } from "./lines";
import type { Rectangle } from "./rectangle";

/** The share of a window unless a ratio says otherwise. */
const HALF = 0.5;

/**
 * The layout "BSP": each window takes its share of what is left, first from the left, then from the
 * top, and so on. The last one gets the rest.
 *
 * Only the first ratio of the columns and of the rows counts, at every step.
 *
 * @param task - The windows and the area.
 * @returns The windows from the largest to the smallest.
 */
export function binarySplit({ area, count, options }: Task): Rectangle[] {
  const windows: Rectangle[] = [];
  let left = area;
  while (windows.length < count - 1) {
    const isFromLeft = windows.length % 2 === 0;
    const [window = left, rest = left] = isFromLeft
      ? sideBySide(left, 2, [options.columnRatios[0] ?? HALF])
      : belowEachOther(left, 2, [options.rowRatios[0] ?? HALF]);
    windows.push(window);
    left = rest;
  }
  return [...windows, left];
}
