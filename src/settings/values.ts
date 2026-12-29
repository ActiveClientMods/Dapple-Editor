import type { PathStep } from "../backend/generated/PathStep";
import type { JsonValue } from "../backend/generated/serde_json/JsonValue";

/** The way from the whole file to a value in it. An empty one means the whole file. */
export type SettingsPath = readonly PathStep[];

/** An object of the settings file. */
export type JsonObject = Record<string, JsonValue>;

/**
 * Tells whether a value is an object with names.
 *
 * @param value - The value.
 * @returns Whether it is one, and no list.
 */
export function isObject(value: JsonValue | undefined): value is JsonObject {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/**
 * Finds a value.
 *
 * @param whole - Where to start.
 * @param path - The way to it.
 * @returns The value, or nothing if it isn't there. `null` counts as not there, as in komorebi.
 */
export function valueAt(whole: JsonValue | undefined, path: SettingsPath): JsonValue | undefined {
  let value = whole;
  for (const step of path) {
    if (typeof step === "number") value = Array.isArray(value) ? value[step] : undefined;
    else value = isObject(value) && Object.hasOwn(value, step) ? value[step] : undefined;
  }
  return value ?? undefined;
}

/**
 * Compares two values. The order of names doesn't matter.
 *
 * @param one - A value.
 * @param other - Another one.
 * @returns Whether they mean the same.
 */
export function isSame(one: JsonValue | undefined, other: JsonValue | undefined): boolean {
  if (one === other) return true;
  if (Array.isArray(one) && Array.isArray(other)) {
    return one.length === other.length && one.every((value, index) => isSame(value, other[index]));
  }
  if (!isObject(one) || !isObject(other)) return false;
  const names = Object.keys(one);
  return (
    names.length === Object.keys(other).length &&
    names.every((name) => Object.hasOwn(other, name) && isSame(one[name], other[name]))
  );
}
