import type { Task } from "./layout";
import { sideBySide } from "./lines";
import type { Rectangle } from "./rectangle";

/**
 * Finds the first visible column.
 *
 * komorebi moves the columns only as far as the focused one needs. What it shows depends on where
 * the focus came from. This assumes that it came from the last window, the one opened last.
 *
 * @param task - The windows and the options.
 * @param visible - How many columns are visible.
 * @returns The number of the column at the left edge, counted from 0.
 */
function firstVisible({ count, focused, options }: Task, visible: number): number {
  const last = count - visible;
  const wanted = options.isFocusCentred && visible % 2 === 1 ? focused - (visible - 1) / 2 : focused;
  return Math.min(Math.max(wanted, 0), last);
}

/**
 * The layout "Scrolling": columns of the same width, of which only some fit on the monitor.
 *
 * @param task - The windows, the area and the focused window.
 * @returns The windows from left to right. Those that don't fit lie beside the area.
 */
export function scrolling(task: Task): Rectangle[] {
  const { area, count, options } = task;
  const visible = Math.min(count, options.scrollingColumns);
  const first = firstVisible(task, visible);
  const shown = sideBySide(area, visible);
  const width = Math.floor(area.width / visible);
  return Array.from(
    { length: count },
    (_, index) => shown[index - first] ?? { ...area, left: area.left + (index - first) * width, width },
  );
}
