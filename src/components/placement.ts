import type { Rectangle } from "../layouts/rectangle";

/**
 * Puts something at its place in a drawing to scale.
 *
 * @param area - Its place. A negative size counts as none.
 * @param around - The place of what the drawing shows.
 * @returns The styles for an element with an absolute position.
 */
export function placeIn(area: Rectangle, around: Rectangle): string {
  const share = (length: number, whole: number) => `${(length / whole) * 100}%`;
  return [
    `left: ${share(area.left - around.left, around.width)}`,
    `top: ${share(area.top - around.top, around.height)}`,
    `width: ${share(Math.max(0, area.width), around.width)}`,
    `height: ${share(Math.max(0, area.height), around.height)}`,
  ].join("; ");
}
