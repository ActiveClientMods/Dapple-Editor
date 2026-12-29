/**
 * Gives the fields for rules access to the open windows, however deep on a page they are.
 *
 * @packageDocumentation
 */
import { getContext, setContext } from "svelte";
import type { OpenWindows } from "../../state/open-windows.svelte";

/** Under which key the components of a page find the windows. */
export const WINDOWS = Symbol("windows");

/**
 * Gives all components below access to the open windows.
 *
 * @param windows - The windows.
 */
export function setWindows(windows: OpenWindows): void {
  setContext(WINDOWS, windows);
}

/**
 * Finds the open windows.
 *
 * @returns The windows.
 */
export function getWindows(): OpenWindows {
  return getContext<OpenWindows>(WINDOWS);
}
