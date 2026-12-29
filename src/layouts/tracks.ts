/** A column without its height, or a row without its width. */
export interface Track {
  /** Where it starts. */
  readonly start: number;
  /** How wide or high it is. */
  readonly size: number;
}

/**
 * Divides a length into columns or rows.
 *
 * Each ratio gives one of them its share of the whole length, from the first one on. The others
 * share the rest equally. Sizes are rounded down, and the last one gets what is left.
 *
 * @param start - Where the first one starts.
 * @param length - The length to divide.
 * @param count - How many there are, at least one.
 * @param ratios - Shares between 0 and 1. The last column or row never uses one.
 * @returns The columns or rows in order.
 */
export function divide(start: number, length: number, count: number, ratios: readonly number[] = []): Track[] {
  const fixed = ratios.slice(0, count - 1).map((ratio) => Math.floor(length * ratio));
  const rest = length - fixed.reduce((sum, size) => sum + size, 0);
  const equal = Math.floor(rest / (count - fixed.length));

  const tracks: Track[] = [];
  let next = start;
  for (let index = 0; index < count; index++) {
    const size = index === count - 1 ? start + length - next : (fixed[index] ?? equal);
    tracks.push({ start: next, size });
    next += size;
  }
  return tracks;
}
