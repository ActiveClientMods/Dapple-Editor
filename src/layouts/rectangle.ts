/** A rectangle on the desktop, in pixels. */
export interface Rectangle {
  /** The distance from the left edge of the desktop. It is negative on a monitor further left. */
  readonly left: number;
  /** The distance from the upper edge of the desktop. */
  readonly top: number;
  /** The width. */
  readonly width: number;
  /** The height. */
  readonly height: number;
}

/**
 * Moves all four edges of a rectangle inwards.
 *
 * @param rectangle - The rectangle.
 * @param distance - How far. A negative distance moves them outwards.
 * @returns The smaller rectangle. Its size can be negative when there is too little space.
 */
export function inset(rectangle: Rectangle, distance: number): Rectangle {
  return {
    left: rectangle.left + distance,
    top: rectangle.top + distance,
    width: rectangle.width - 2 * distance,
    height: rectangle.height - 2 * distance,
  };
}
