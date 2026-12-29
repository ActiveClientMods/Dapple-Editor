/** The smallest share that komorebi accepts. */
const SMALLEST = 0.1;

/** The largest share that komorebi accepts. */
const LARGEST = 0.9;

/**
 * Brings the ratios of a settings file into the form that komorebi uses.
 *
 * @param ratios - The ratios as they are written.
 * @returns The ratios between 0.1 and 0.9, up to the one with which their sum reaches 1.
 */
export function usableRatios(ratios: readonly number[]): number[] {
  const usable: number[] = [];
  let sum = 0;
  for (const written of ratios) {
    const ratio = Math.min(Math.max(written, SMALLEST), LARGEST);
    sum += ratio;
    if (sum >= 1) break;
    usable.push(ratio);
  }
  return usable;
}
