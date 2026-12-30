import { PREFERENCE_CONTEXT } from "../../../src/features/preferences/preferences";
import { WINDOWS } from "../../../src/features/rules/windows";
import { OpenWindows } from "../../../src/state/open-windows.svelte";
import { PreferenceState } from "../../../src/state/preferences.svelte";
import type { FakeBackend } from "./fake-backend";

/**
 * Collects what components find around them in the whole window, for a test that shows only a part of it.
 *
 * @param backend - Stands in for the Rust part.
 * @returns The contexts for `render`.
 */
export function contextsFor(backend: FakeBackend): Map<symbol, unknown> {
  return new Map<symbol, unknown>([
    [WINDOWS, new OpenWindows(backend)],
    [PREFERENCE_CONTEXT, new PreferenceState(backend)],
  ]);
}
