import type { Desktop } from "../../../src/backend/generated/Desktop";
import type { Monitor } from "../../../src/backend/generated/Monitor";

/**
 * Invents a monitor of 1600 by 900 pixels with a taskbar of 100 pixels.
 *
 * @param name - Its name. Settings call it `<name>-id`.
 * @param left - Where it starts.
 * @returns The monitor.
 */
function inventMonitor(name: string, left = 0): Monitor {
  const area = { left, top: 0, width: 1600, height: 900 };
  return { name, ids: [`${name}-id`], area, workArea: { ...area, height: 800 } };
}

/**
 * Invents a desktop with monitors side by side.
 *
 * @param names - The names of the monitors.
 * @param isCertain - Whether komorebi named them.
 * @returns The desktop.
 */
export function inventDesktop(names: readonly string[], isCertain = true): Desktop {
  const monitors = names.map((name, index) => inventMonitor(name, index * 1600));
  return { monitors, isCertain, unmeasuredVersion: null };
}
