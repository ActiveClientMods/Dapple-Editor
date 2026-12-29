import type { Task } from "./layout";
import { belowEachOther, sideBySide } from "./lines";
import type { Rectangle } from "./rectangle";

/**
 * The layout "Grid". When the windows can't fill it, the first columns have one row less.
 *
 * Ratios change the columns but not the rows.
 *
 * @param task - The windows and the area.
 * @returns The windows column by column, each from top to bottom.
 */
export function grid({ area, count, options }: Task): Rectangle[] {
  const columnCount = options.gridRows ? Math.ceil(count / options.gridRows) : Math.ceil(Math.sqrt(count));
  const rowCount = Math.floor(count / columnCount);
  const fuller = count % columnCount;
  return sideBySide(area, columnCount, options.columnRatios).flatMap((column, index) =>
    belowEachOther(column, index < columnCount - fuller ? rowCount : rowCount + 1),
  );
}
