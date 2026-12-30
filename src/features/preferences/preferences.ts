/**
 * Lets every component know what the user chose for Dapple itself.
 *
 * @packageDocumentation
 */
import { getContext, setContext } from "svelte";
import type { PreferenceState } from "../../state/preferences.svelte";

/** Under which key the components find the preferences. */
export const PREFERENCE_CONTEXT = Symbol("preferences");

/**
 * Gives all components below access to the preferences.
 *
 * @param preferences - The preferences.
 */
export function setPreferences(preferences: PreferenceState): void {
  setContext(PREFERENCE_CONTEXT, preferences);
}

/**
 * Finds the preferences.
 *
 * @returns The preferences.
 */
export function getPreferences(): PreferenceState {
  return getContext<PreferenceState>(PREFERENCE_CONTEXT);
}
