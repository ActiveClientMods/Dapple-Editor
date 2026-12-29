import { binarySplit } from "./binary-split";
import { type Flip, mirror } from "./flip";
import { grid } from "./grid";
import type { Layout, Task } from "./layout";
import { columns, rows } from "./lines";
import { usableRatios } from "./ratios";
import type { Rectangle } from "./rectangle";
import { scrolling } from "./scrolling";
import { horizontalStack, rightMainVerticalStack, ultrawideVerticalStack, verticalStack } from "./stacks";

/** The layouts that Dapple can draw, under their names in the settings file. */
const LAYOUTS = {
  BSP: binarySplit,
  Columns: columns,
  Rows: rows,
  VerticalStack: verticalStack,
  HorizontalStack: horizontalStack,
  UltrawideVerticalStack: ultrawideVerticalStack,
  Grid: grid,
  RightMainVerticalStack: rightMainVerticalStack,
  Scrolling: scrolling,
} as const satisfies Record<string, Layout>;

/** The name of a layout that Dapple can draw. */
export type LayoutName = keyof typeof LAYOUTS;

/** The names of all layouts that Dapple can draw. */
export const LAYOUT_NAMES = Object.keys(LAYOUTS) as readonly LayoutName[];

/**
 * Tells whether Dapple can draw a layout. A newer komorebi can have more of them.
 *
 * @param name - The name from the settings file.
 * @returns Whether `arrange` knows it.
 */
export function isKnownLayout(name: string): name is LayoutName {
  return Object.hasOwn(LAYOUTS, name);
}

/**
 * Arranges windows as komorebi does, without the gaps between them.
 *
 * The result was compared with komorebi 0.1.41 to the pixel. Two things can differ on a real
 * desktop: windows with a minimum size, and windows that somebody resized by hand.
 *
 * @param name - The layout.
 * @param task - The windows and the area, already without the workspace padding.
 * @param flip - How the layout is mirrored. A layout that scrolls ignores it.
 * @returns One rectangle for each window, in the order in which komorebi counts them.
 */
export function arrange(name: LayoutName, task: Task, flip?: Flip): Rectangle[] {
  if (task.count < 1) return [];
  const options = {
    ...task.options,
    columnRatios: usableRatios(task.options.columnRatios),
    rowRatios: usableRatios(task.options.rowRatios),
  };
  const windows = LAYOUTS[name]({ ...task, options });
  return name === "Scrolling" ? windows : mirror(windows, task.area, flip);
}
