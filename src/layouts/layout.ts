import type { Rectangle } from "./rectangle";

/** What a layout can be adjusted with. */
export interface LayoutOptions {
  /** The shares of the columns, as they are in the settings file. */
  readonly columnRatios: readonly number[];
  /** The shares of the rows, as they are in the settings file. */
  readonly rowRatios: readonly number[];
  /** The most rows in a column of the grid. Without it, komorebi chooses. At least 1, komorebi crashes with 0. */
  readonly gridRows?: number | undefined;
  /** How many columns are visible when a workspace scrolls. At least 1, komorebi gets stuck with 0. */
  readonly scrollingColumns: number;
  /** Whether the focused column stays in the middle when a workspace scrolls. */
  readonly isFocusCentred: boolean;
}

/** The options of a layout that nobody adjusted. */
export const PLAIN_OPTIONS: LayoutOptions = {
  columnRatios: [],
  rowRatios: [],
  scrollingColumns: 3,
  isFocusCentred: false,
};

/** Everything that a layout needs to arrange windows. */
export interface Task {
  /** Where the windows go. */
  readonly area: Rectangle;
  /** How many windows there are, at least one. */
  readonly count: number;
  /** How the layout is adjusted. */
  readonly options: LayoutOptions;
  /** The number of the focused window, counted from 0. Only a layout that scrolls needs it. */
  readonly focused: number;
}

/** Arranges windows, in the order in which komorebi counts them, without gaps. */
export type Layout = (task: Task) => Rectangle[];
