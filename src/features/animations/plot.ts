import type { Curve } from "../../settings/curves";

/** How far a curve can be seen above and below its usual range. Its time always fits. */
export interface Frame {
  /** The lowest value in view. */
  readonly lowest: number;
  /** The highest value in view. */
  readonly highest: number;
}

/** How many pieces the line of a curve has. */
const PIECES = 120;

/** The space around the range from 0 to 1 that is always in view. */
const MARGIN = 0.2;

/** The space at the left and right side, as a part of the width. */
const SIDE = 0.05;

/** All moments at which a curve is drawn. */
const TIMES = Array.from({ length: PIECES + 1 }, (_, index) => index / PIECES);

/**
 * Finds the part of the plane that shows a whole curve.
 *
 * @param curve - The curve.
 * @returns The part. Without anything outside of the usual range, it is the same for all curves.
 */
export function frameOf(curve: Curve): Frame {
  const values = TIMES.map(curve);
  return {
    lowest: Math.min(-MARGIN, Math.min(...values) - MARGIN / 2),
    highest: Math.max(1 + MARGIN, Math.max(...values) + MARGIN / 2),
  };
}

/**
 * Finds the place of a moment.
 *
 * @param time - The moment, from 0 to 1.
 * @returns The percentage of the width.
 */
export function toLeft(time: number): string {
  return `${(SIDE + time * (1 - 2 * SIDE)) * 100}%`;
}

/**
 * Finds the place of a value.
 *
 * @param frame - What is in view.
 * @param value - The value.
 * @returns The percentage of the height, from the top.
 */
export function toTop({ lowest, highest }: Frame, value: number): string {
  return `${((highest - value) / (highest - lowest)) * 100}%`;
}

/**
 * Draws a curve on a plane of 100 by 100.
 *
 * @param curve - The curve.
 * @param frame - What is in view.
 * @returns The line for an SVG path.
 */
export function drawCurve(curve: Curve, frame: Frame): string {
  const points = TIMES.map((time) => `${parseFloat(toLeft(time))},${parseFloat(toTop(frame, curve(time)))}`);
  return `M${points.join("L")}`;
}
