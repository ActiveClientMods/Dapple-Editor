import type { Task } from "./layout";
import { belowEachOther, sideBySide } from "./lines";
import type { Rectangle } from "./rectangle";

/** The share of the main window unless a ratio says otherwise. */
const HALF = 0.5;

/** The share of the left window beside a main window in the middle. */
const QUARTER = 0.25;

/**
 * The layout "VerticalStack": the main window on the left, the others below each other on the right.
 *
 * @param task - The windows and the area.
 * @returns The main window first.
 */
export function verticalStack({ area, count, options }: Task): Rectangle[] {
  if (count === 1) return [area];
  const [main = area, side = area] = sideBySide(area, 2, [options.columnRatios[0] ?? HALF]);
  return [main, ...belowEachOther(side, count - 1, options.rowRatios)];
}

/**
 * The layout "RightMainVerticalStack": the main window on the right, the others on the left.
 *
 * @param task - The windows and the area.
 * @returns The main window first.
 */
export function rightMainVerticalStack({ area, count, options }: Task): Rectangle[] {
  if (count === 1) return [area];
  const width = Math.floor(area.width * (options.columnRatios[0] ?? HALF));
  const main = { ...area, left: area.left + area.width - width, width };
  const side = { ...area, width: area.width - width };
  return [main, ...belowEachOther(side, count - 1, options.rowRatios)];
}

/**
 * The layout "HorizontalStack": the main window on top, the others next to each other below it.
 *
 * @param task - The windows and the area.
 * @returns The main window first.
 */
export function horizontalStack({ area, count, options }: Task): Rectangle[] {
  if (count === 1) return [area];
  const [main = area, below = area] = belowEachOther(area, 2, [options.rowRatios[0] ?? HALF]);
  return [main, ...sideBySide(below, count - 1, options.columnRatios)];
}

/**
 * The layout "UltrawideVerticalStack": the main window in the middle, the second one on its left,
 * the others below each other on its right.
 *
 * The first ratio belongs to the main window, the second one to the window on the left.
 *
 * @param task - The windows and the area.
 * @returns The main window first, then the left one.
 */
export function ultrawideVerticalStack(task: Task): Rectangle[] {
  const { area, count, options } = task;
  if (count <= 2) return rightMainVerticalStack(task);
  const [mainRatio = HALF, leftRatio = QUARTER] = options.columnRatios;
  const [left = area, main = area, right = area] = sideBySide(area, 3, [leftRatio, mainRatio]);
  return [main, left, ...belowEachOther(right, count - 2, options.rowRatios)];
}
