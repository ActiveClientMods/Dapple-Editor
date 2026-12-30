import { inset, type Rectangle } from "../../layouts/rectangle";
import type { Focus, Look } from "../../settings/look";

/** The part of a desktop that the preview shows, in pixels. */
export const DESKTOP: Rectangle = { left: 0, top: 0, width: 720, height: 450 };

/** The space around the workspace and around each window. */
const PADDING = 10;

/** How much of the width the left window has. A stack needs more space for its tabs. */
const LEFT_SHARE = 0.65;

/** The size of a floating window. */
const FLOATING = { width: 330, height: 210 };

/** A window that is invented for the preview. */
interface InventedWindow {
  /** Its title. */
  readonly title: string;
  /** Its program. */
  readonly program: string;
}

/** The windows. The first one has the focus. */
const [FIRST, SECOND, THIRD] = [
  { title: "Songs", program: "player" },
  { title: "To do", program: "notes" },
  { title: "Inbox", program: "mail" },
] as const satisfies readonly InventedWindow[];

/** A tab above a window. */
export interface Tab {
  /** Its text. */
  readonly text: string;
  /** Where it is, counted from the space for all tabs. */
  readonly area: Rectangle;
  /** Whether its window is on top. */
  readonly isOnTop: boolean;
}

/** A place with one window, or several on top of each other. */
export interface Spot {
  /** The window on top. */
  readonly title: string;
  /** Where the window is. */
  readonly window: Rectangle;
  /** The space for the window and its border. */
  readonly around: Rectangle;
  /** Which border colour it gets. */
  readonly state: Focus | "unfocused";
  /** The space for the tabs. What doesn't fit is cut off. */
  readonly bar: Rectangle;
  /** The tabs, with their places in this space. */
  readonly tabs: readonly Tab[];
}

/**
 * Puts windows on the desktop of the preview.
 *
 * @param look - How komorebi draws what is around them.
 * @param focus - What has the focus.
 * @returns The places from the back to the front.
 */
export function arrangeScene(look: Look, focus: Focus): Spot[] {
  const area = inset(DESKTOP, PADDING);
  const split = Math.round(area.width * LEFT_SHARE);
  const left = inset({ ...area, width: split }, PADDING);
  const right = inset({ ...area, left: area.left + split, width: area.width - split }, PADDING);
  switch (focus) {
    case "single":
      return [toSpot(look, left, "single", [FIRST]), toSpot(look, right, "unfocused", [SECOND])];
    case "stack":
      return [toSpot(look, left, "stack", [FIRST, SECOND]), toSpot(look, right, "unfocused", [THIRD])];
    case "monocle":
      return [toSpot(look, inset(area, PADDING), "monocle", [FIRST])];
    case "floating": {
      const middle = {
        left: (DESKTOP.width - FLOATING.width) / 2,
        top: (DESKTOP.height - FLOATING.height) / 2,
        ...FLOATING,
      };
      return [
        toSpot(look, left, "unfocused", [SECOND]),
        toSpot(look, right, "unfocused", [THIRD]),
        toSpot(look, middle, "floating", [FIRST]),
      ];
    }
  }
}

/**
 * Puts windows on top of each other at one place.
 *
 * @param look - How komorebi draws what is around them.
 * @param cell - The place, with the space for tabs and the border.
 * @param state - Which border colour it gets.
 * @param windows - The windows. The first one is on top.
 * @returns The place with everything that belongs to it.
 */
function toSpot(
  { border, tabs }: Look,
  cell: Rectangle,
  state: Spot["state"],
  windows: readonly [InventedWindow, ...InventedWindow[]],
): Spot {
  const hasTabs = state !== "floating" && (tabs.mode === "always" || (tabs.mode === "onStack" && windows.length > 1));
  const above = hasTabs ? tabs.height + PADDING : 0;
  const around = { ...cell, top: cell.top + above, height: cell.height - above };
  return {
    title: windows[0].title,
    window: inset(around, border ? border.width + border.offset : 0),
    around,
    state,
    bar: { ...cell, height: tabs.height },
    tabs: !hasTabs
      ? []
      : windows.map(({ title, program }, index) => ({
          text: tabs.hasTitles ? title : program,
          area: { left: index * (tabs.width + PADDING), top: 0, width: tabs.width, height: tabs.height },
          isOnTop: index === 0,
        })),
  };
}
