import type { Desktop } from "../backend/generated/Desktop";
import type { Monitor } from "../backend/generated/Monitor";
import type { JsonValue } from "../backend/generated/serde_json/JsonValue";
import { isObject } from "./values";

/** A connected monitor and its place in the settings file. */
export interface PlacedMonitor {
  /** The monitor. */
  readonly monitor: Monitor;
  /** The position of its settings in the list `monitors`. The file may not have that many. */
  readonly index: number;
}

/**
 * Finds out which settings each monitor uses.
 *
 * A monitor that `display_index_preferences` names uses the settings at that position. All others
 * take the first free positions, in the order in which komorebi counts them. Positions that are kept
 * for a monitor stay free, also when it isn't connected. This was measured, see `docs/layouts.md`.
 *
 * Without komorebi, nobody knows what it calls the monitors. Then the order of Windows is the best guess.
 *
 * @param desktop - What is connected.
 * @param preferences - The value of `display_index_preferences`, if there is one.
 * @returns The monitors in the same order.
 */
export function placeMonitors(desktop: Desktop, preferences: JsonValue | undefined): PlacedMonitor[] {
  const kept = new Map(
    desktop.isCertain && isObject(preferences)
      ? Object.entries(preferences).map(([index, id]) => [Number(index), id] as const)
      : [],
  );
  let next = 0;
  return desktop.monitors.map((monitor) => {
    const own = [...kept].find(([, id]) => typeof id === "string" && monitor.ids.includes(id));
    if (own) return { monitor, index: own[0] };
    while (kept.has(next)) next++;
    return { monitor, index: next++ };
  });
}
