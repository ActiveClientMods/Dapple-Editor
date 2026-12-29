import type { Monitor } from "../../../src/backend/generated/Monitor";

/**
 * Invents a monitor of 1600 by 900 pixels with a taskbar of 100 pixels.
 *
 * @param name - Its name. Settings call it `<name>-id`.
 * @param left - Where it starts.
 * @returns The monitor.
 */
export function inventMonitor(name: string, left = 0): Monitor {
  const area = { left, top: 0, width: 1600, height: 900 };
  return { name, ids: [`${name}-id`], area, workArea: { ...area, height: 800 } };
}
