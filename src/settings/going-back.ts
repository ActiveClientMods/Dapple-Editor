/**
 * Knows when a setting can go back to what komorebi uses without it.
 *
 * @packageDocumentation
 */
import type { JsonValue } from "../backend/generated/serde_json/JsonValue";
import type { Setting } from "../backend/generated/Setting";
import { isSame, type SettingsPath } from "./values";

/**
 * Tells whether taking a setting out of the file would change anything for the user.
 *
 * @param setting - The setting.
 * @param path - The way to it.
 * @param value - What the file has for it, if anything.
 * @param all - The settings at the top of the file. A monitor or a workspace follows the one with the same name, so
 * its own value counts even if it is the default.
 * @returns Whether it can go back.
 */
export function canGoBack(
  setting: Setting,
  path: SettingsPath,
  value: JsonValue | undefined,
  all: readonly Setting[],
): boolean {
  if (value === undefined || setting.isRequired) return false;
  const follows = path.length > 1 && all.some(({ name }) => name === setting.name);
  return follows || setting.default === null || !isSame(value, setting.default);
}
