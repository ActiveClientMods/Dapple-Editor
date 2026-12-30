/** Between which numbers a field can go. */
export interface Limits {
  /** The smallest number. */
  readonly smallest: number | null;
  /** The largest number. */
  readonly largest: number | null;
}

/** How many steps a large one counts for. */
export const LARGE = 10;

/** Smaller differences come from the way computers count and not from the person. */
const NOTHING = 1e-6;

/**
 * Goes from a number to the next ones. All steps end on a multiple of the step, so 0.315 is followed by 0.32.
 *
 * @param value - The number.
 * @param step - How far one step goes.
 * @param count - How many steps to go. A negative count goes down.
 * @param limits - Where to stop.
 * @returns The new number, without digits that nobody wrote.
 */
export function takeSteps(value: number, step: number, count: number, limits: Limits): number {
  const steps = value / step;
  const start = count > 0 ? Math.floor(steps + NOTHING) : Math.ceil(steps - NOTHING);
  const digits = step.toString().split(".")[1]?.length ?? 0;
  const next = Number(((start + count) * step).toFixed(digits));
  return Math.min(Math.max(next, limits.smallest ?? -Infinity), limits.largest ?? Infinity);
}
