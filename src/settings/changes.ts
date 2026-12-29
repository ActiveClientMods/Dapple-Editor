import type { JsonValue } from "../backend/generated/serde_json/JsonValue";
import { isObject, isSame, type SettingsPath } from "./values";

/** One setting that saving would change. */
export interface Change {
  /** The way to the setting. */
  readonly path: SettingsPath;
  /** Its value on the disk, or nothing if it isn't there. */
  readonly before: JsonValue | undefined;
  /** Its new value, or nothing if it goes away. */
  readonly after: JsonValue | undefined;
}

/**
 * Finds the settings in which two states of a file differ.
 *
 * Groups are followed to the setting inside of them that differs. So are lists as long as they have
 * the same length. Otherwise the whole list counts as one change.
 *
 * @param before - The state on the disk.
 * @param after - The state with all changes.
 * @param path - The way to both.
 * @returns The changes in the order of the file, with new settings last.
 */
export function findChanges(
  before: JsonValue | undefined,
  after: JsonValue | undefined,
  path: SettingsPath = [],
): Change[] {
  if (isSame(before, after)) return [];
  if (Array.isArray(before) && Array.isArray(after) && before.length === after.length) {
    return before.flatMap((value, index) => findChanges(value, after[index], [...path, index]));
  }
  if (isObject(before) && isObject(after)) {
    const names = new Set([...Object.keys(before), ...Object.keys(after)]);
    return [...names].flatMap((name) => findChanges(before[name], after[name], [...path, name]));
  }
  return [{ path, before, after }];
}
