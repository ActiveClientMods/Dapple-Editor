/**
 * Puts changes into words.
 *
 * @packageDocumentation
 */
import type { SettingChange } from "../backend/generated/SettingChange";
import type { JsonValue } from "../backend/generated/serde_json/JsonValue";
import type { SettingsPath } from "./values";
import { mention, toWords } from "./words";

/**
 * Writes the way to a value as in a program.
 *
 * @param path - The way.
 * @returns The text, such as `monitors[0].workspaces[1].layout`.
 */
export function writePath(path: SettingsPath): string {
  return path
    .map((step) => (typeof step === "number" ? `[${step}]` : `.${step}`))
    .join("")
    .replace(/^\./, "");
}

/**
 * Names a value by the last name on the way to it.
 *
 * @param path - The way.
 * @returns The name in words, such as "Layout", or "Ignore rules, number 2" for an element of a list.
 */
export function nameOf(path: SettingsPath): string {
  const name = path.findLast((step) => typeof step === "string");
  const last = path.at(-1);
  const words = name === undefined ? "The whole file" : toWords(name);
  return typeof last === "number" ? `${words}, number ${last + 1}` : words;
}

/**
 * Describes both values of a change in a few characters. Two lists of different lengths would look alike,
 * so their lengths are named instead.
 *
 * @param change - The change.
 * @returns What was there and what comes.
 */
export function describeValues({ before, after }: SettingChange): { before: string; after: string } {
  const areLists = Array.isArray(before) && Array.isArray(after) && before.length !== after.length;
  const describe = (value: JsonValue | null): string => {
    if (value === null) return "Not set";
    return areLists && Array.isArray(value) ? countEntries(value.length) : mention(value);
  };
  return { before: describe(before), after: describe(after) };
}

/**
 * Says how long a list is.
 *
 * @param count - The number of its elements.
 * @returns The words.
 */
function countEntries(count: number): string {
  if (count === 0) return "Empty";
  return count === 1 ? "1 entry" : `${count} entries`;
}
