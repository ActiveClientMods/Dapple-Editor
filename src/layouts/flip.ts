import type { Rectangle } from "./rectangle";

/** How a finished layout is mirrored, in the words of the settings file. */
export type Flip = "Horizontal" | "Vertical" | "HorizontalAndVertical";

/** All ways to mirror a layout. */
export const FLIPS: readonly Flip[] = ["Horizontal", "Vertical", "HorizontalAndVertical"];

/**
 * Reads the way to mirror a layout.
 *
 * @param value - A value from the settings file.
 * @returns The way, or nothing if it is something else.
 */
export function toFlip(value: unknown): Flip | undefined {
  return FLIPS.find((flip) => flip === value);
}

/**
 * Mirrors windows inside their area.
 *
 * @param windows - The windows.
 * @param area - The area that they fill.
 * @param flip - Which sides change places. Without it, nothing changes.
 * @returns The mirrored windows in the same order.
 */
export function mirror(windows: readonly Rectangle[], area: Rectangle, flip: Flip | undefined): Rectangle[] {
  const swapsLeftAndRight = flip === "Horizontal" || flip === "HorizontalAndVertical";
  const swapsTopAndBottom = flip === "Vertical" || flip === "HorizontalAndVertical";
  return windows.map((window) => ({
    ...window,
    left: swapsLeftAndRight ? 2 * area.left + area.width - window.left - window.width : window.left,
    top: swapsTopAndBottom ? 2 * area.top + area.height - window.top - window.height : window.top,
  }));
}
