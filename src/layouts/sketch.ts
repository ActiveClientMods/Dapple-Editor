import { arrange, isKnownLayout } from "./arrange";
import type { Flip } from "./flip";
import { PLAIN_OPTIONS } from "./layout";
import { inset, type Rectangle } from "./rectangle";

/** The space around a window, as a share of the shorter side of the monitor. */
const GAP = 0.02;

/**
 * Arranges windows for a small picture. The gaps are wide enough to be seen.
 *
 * @param layout - The name of the layout.
 * @param area - The shape of the monitor.
 * @param count - The number of windows.
 * @param flip - How the layout is mirrored.
 * @returns The windows. There are none if Dapple can't draw this layout.
 */
export function sketch(layout: string, area: Rectangle, count: number, flip?: Flip): Rectangle[] {
  if (!isKnownLayout(layout)) return [];
  const gap = Math.min(area.width, area.height) * GAP;
  const task = { area: inset(area, gap), count, focused: count - 1, options: PLAIN_OPTIONS };
  return arrange(layout, task, flip).map((window) => inset(window, gap));
}
